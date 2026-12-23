use std::time::Instant;

use laravel::console::{Console, command};
use laravel::db::{self, values};

use crate::config::services::Embeddings;
use crate::models::{Incident, Subscriber, Subscription, Team};
use crate::services::relevance::{self, Mode};

#[command("spike:seed-subscribers")]
pub async fn seed_subscribers(
    /// The team slug.
    team: String,
    /// How many load-test subscribers to create.
    #[arg(long, default_value_t = 10_000)]
    count: usize,
    console: &mut Console,
) -> laravel::Result<()> {
    let Some(team) = Team::query().filter(Team::slug.eq(team.as_str())).first().await? else {
        return Err(laravel::Error::msg(format!("team `{team}` not found")));
    };

    let now = laravel::now();

    for chunk_start in (0..count).step_by(500) {
        let chunk_end = (chunk_start + 500).min(count);

        let rows: Vec<_> = (chunk_start..chunk_end)
            .map(|index| {
                values! {
                    email: format!("loadtest-{index}@example.com"),
                    verified_at: Some(now.clone()),
                    created_at: now.clone(),
                    updated_at: now.clone(),
                }
            })
            .collect();

        db::table("subscribers").insert_or_ignore(rows).await?;
    }

    let subscribers: Vec<Subscriber> = Subscriber::query()
        .filter(Subscriber::email.like("loadtest-%@example.com"))
        .get()
        .await?;

    for chunk in subscribers.chunks(500) {
        let rows: Vec<_> = chunk
            .iter()
            .map(|subscriber| {
                values! {
                    subscriber_id: subscriber.id,
                    team_id: team.id,
                    channel: "email",
                    verified_at: Some(now.clone()),
                    created_at: now.clone(),
                    updated_at: now.clone(),
                }
            })
            .collect();

        db::table("subscriptions").insert_or_ignore(rows).await?;
    }

    let subscriptions = Subscription::query()
        .filter(Subscription::team_id.eq(team.id))
        .count()
        .await?;

    console.success(format!(
        "Team `{}` has {} load-test subscribers and {} subscriptions.",
        team.slug,
        subscribers.len(),
        subscriptions
    ));

    Ok(())
}

#[command("spike:seed-incidents")]
pub async fn seed_incidents(
    /// The team slug.
    team: String,
    /// How many load-test incidents to create.
    #[arg(long, default_value_t = 10_000)]
    count: usize,
    console: &mut Console,
) -> laravel::Result<()> {
    let Some(team) = Team::query().filter(Team::slug.eq(team.as_str())).first().await? else {
        return Err(laravel::Error::msg(format!("team `{team}` not found")));
    };

    let components = ["database", "cache", "queue", "network"];
    let symptoms = [
        "elevated latency",
        "connection timeouts",
        "saturated workers",
        "packet loss",
    ];

    for chunk_start in (0..count).step_by(500) {
        let chunk_end = (chunk_start + 500).min(count);
        let now = laravel::now();

        let rows: Vec<_> = (chunk_start..chunk_end)
            .map(|index| {
                let component = components[index % components.len()];
                let symptom = symptoms[index % symptoms.len()];

                values! {
                    team_id: team.id,
                    title: format!("{component} {symptom} #{index}"),
                    summary: format!("Customers report {symptom} in the {component} tier."),
                    status: "resolved",
                    impact: "minor",
                    started_at: now.clone(),
                    resolved_at: Some(now.clone()),
                    created_at: now.clone(),
                    updated_at: now.clone(),
                }
            })
            .collect();

        db::table("incidents").insert(rows).await?;
    }

    let total = Incident::query().filter(Incident::team_id.eq(team.id)).count().await?;

    console.success(format!("Team `{}` now has {} incidents.", team.slug, total));

    Ok(())
}

#[command("spike:search")]
pub async fn search(
    /// The search terms.
    terms: String,
    /// Rank by meaning instead of text.
    #[arg(long)]
    semantic: bool,
    /// Combine text and meaning.
    #[arg(long)]
    hybrid: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let started = std::time::Instant::now();
    let query = Incident::search(terms.as_str());

    let results = if semantic {
        query.semantic().limit(10).get().await?
    } else if hybrid {
        query.hybrid().limit(10).get().await?
    } else {
        query.limit(10).get().await?
    };

    console.info(format!("{} results in {:?}", results.len(), started.elapsed()));

    for incident in results {
        console.info(format!("#{} {}", incident.id, incident.title));
    }

    Ok(())
}

#[command("spike:search-relevance")]
pub async fn search_relevance(
    /// The team slug to seed the fixture incidents into.
    #[arg(long, default_value = "siren")]
    team: String,
    /// Keep the seeded fixture incidents after evaluation.
    #[arg(long)]
    keep: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let Some(team) = Team::query().filter(Team::slug.eq(team.as_str())).first().await? else {
        return Err(laravel::Error::msg(format!("team `{team}` not found")));
    };

    let settings = laravel::config().section::<Embeddings>().clone();
    let started = Instant::now();
    let (fixture, ids) = relevance::seed_fixture(team.id).await?;

    console.line(format!(
        "fixture incidents={} queries={} provider={} model={} seed_ms={}",
        fixture.incidents.len(),
        fixture.queries.len(),
        settings.provider,
        settings.model,
        started.elapsed().as_millis()
    ));

    for mode in [Mode::Keyword, Mode::Semantic, Mode::Hybrid] {
        let started = Instant::now();
        let metrics = relevance::evaluate(mode, &fixture, &ids).await?;

        console.line(format!(
            "{} recall@3={:.3} mrr={:.3} elapsed_ms={}",
            mode.label(),
            metrics.recall_at_3,
            metrics.mrr,
            started.elapsed().as_millis()
        ));
    }

    if !keep {
        let incident_ids: Vec<i64> = ids.values().copied().collect();
        Incident::query()
            .filter(Incident::id.is_in(&incident_ids))
            .delete()
            .await?;
    }

    Ok(())
}
