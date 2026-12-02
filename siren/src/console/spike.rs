use laravel::console::{Console, command};
use laravel::db::{self, values};

use crate::models::{Subscriber, Subscription, Team};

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
