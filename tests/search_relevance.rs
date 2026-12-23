use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use app::config::services::Embeddings;
use app::models::{Incident, Team};
use app::services::embeddings::{self, Embedder};
use async_trait::async_trait;
use laravel::db::Vector;
use laravel::testing::prelude::*;
use serde::Deserialize;

const FIXTURE: &str = include_str!("fixtures/search_relevance.json");

#[derive(Deserialize)]
struct RelevanceFixture {
    incidents: Vec<FixtureIncident>,
    queries: Vec<FixtureQuery>,
}

#[derive(Deserialize)]
struct FixtureIncident {
    slug: String,
    title: String,
    summary: String,
}

#[derive(Deserialize)]
struct FixtureQuery {
    query: String,
    relevant: Vec<String>,
}

#[derive(Clone, Copy)]
enum Mode {
    Keyword,
    Semantic,
    Hybrid,
}

struct Metrics {
    recall_at_3: f64,
    mrr: f64,
}

async fn seed_fixture(team_id: i64) -> laravel::Result<(RelevanceFixture, HashMap<String, i64>)> {
    let fixture: RelevanceFixture = serde_json::from_str(FIXTURE)?;
    let mut ids = HashMap::new();

    for document in &fixture.incidents {
        let title = document.title.clone();
        let summary = document.summary.clone();
        let incident = Incident::factory()
            .for_team(team_id)
            .state(move |incident, _| incident.title(title.clone()).summary(summary.clone()))
            .create()
            .await?;
        ids.insert(document.slug.clone(), incident.id);
    }

    Ok((fixture, ids))
}

async fn evaluate(mode: Mode, fixture: &RelevanceFixture, ids: &HashMap<String, i64>) -> laravel::Result<Metrics> {
    let mut total_recall = 0.0;
    let mut total_reciprocal_rank = 0.0;

    for case in &fixture.queries {
        let query = Incident::search(case.query.as_str());
        let results = match mode {
            Mode::Keyword => query.limit(3).get().await?,
            Mode::Semantic => query.semantic().limit(3).get().await?,
            Mode::Hybrid => query.hybrid().limit(3).get().await?,
        };

        let relevant: Vec<i64> = case.relevant.iter().filter_map(|slug| ids.get(slug).copied()).collect();
        let found = results
            .iter()
            .filter(|incident| relevant.contains(&incident.id))
            .count();
        total_recall += found as f64 / relevant.len() as f64;
        total_reciprocal_rank += results
            .iter()
            .position(|incident| relevant.contains(&incident.id))
            .map(|position| 1.0 / (position + 1) as f64)
            .unwrap_or(0.0);
    }

    let count = fixture.queries.len() as f64;

    Ok(Metrics {
        recall_at_3: total_recall / count,
        mrr: total_reciprocal_rank / count,
    })
}

#[test]
fn an_unknown_embedding_provider_is_rejected() {
    let section = Embeddings {
        provider: "not-a-provider".to_owned(),
    };

    match embeddings::from_config(&section) {
        Ok(_) => panic!("unknown embedding provider was accepted"),
        Err(error) => assert!(error.to_string().contains("unknown embedding provider")),
    }
}

#[laravel::test]
async fn the_hand_labeled_relevance_fixture_evaluates_local_search(_app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let (fixture, ids) = seed_fixture(team.id).await?;

    let keyword = evaluate(Mode::Keyword, &fixture, &ids).await?;
    let semantic = evaluate(Mode::Semantic, &fixture, &ids).await?;
    let hybrid = evaluate(Mode::Hybrid, &fixture, &ids).await?;

    println!(
        "keyword recall@3={:.3} mrr={:.3}; semantic recall@3={:.3} mrr={:.3}; hybrid recall@3={:.3} mrr={:.3}",
        keyword.recall_at_3, keyword.mrr, semantic.recall_at_3, semantic.mrr, hybrid.recall_at_3, hybrid.mrr
    );
    assert_eq!(fixture.incidents.len(), 12);
    assert_eq!(fixture.queries.len(), 20);
    assert!(
        keyword.recall_at_3 >= 0.5 && keyword.mrr >= 0.5,
        "keyword baseline regressed: recall@3 {:.3}, MRR {:.3}",
        keyword.recall_at_3,
        keyword.mrr
    );
    assert!(
        hybrid.recall_at_3 >= 0.85 && hybrid.mrr >= 0.85,
        "hybrid baseline regressed: recall@3 {:.3}, MRR {:.3}",
        hybrid.recall_at_3,
        hybrid.mrr
    );
    assert!(
        semantic.recall_at_3 >= 0.8 && semantic.mrr >= 0.8,
        "local semantic baseline regressed: recall@3 {:.3}, MRR {:.3}",
        semantic.recall_at_3,
        semantic.mrr
    );

    Ok(())
}

#[derive(Default)]
struct FakeEmbedder {
    calls: Mutex<Vec<String>>,
}

#[async_trait]
impl Embedder for FakeEmbedder {
    async fn embed(&self, texts: Vec<String>) -> laravel::Result<Vec<Vector>> {
        self.calls
            .lock()
            .expect("fake embedder lock")
            .extend(texts.iter().cloned());

        Ok(texts
            .iter()
            .map(|text| {
                let text = text.to_lowercase();
                let mut values = vec![0.0_f32; 1536];

                if text.contains("checkout") {
                    values[0] = 1.0;
                } else if text.contains("search") {
                    values[1] = 1.0;
                } else {
                    values[2] = 1.0;
                }

                values.into()
            })
            .collect())
    }
}

#[laravel::test]
async fn a_custom_embedder_provider_can_be_swapped_in(app: Application) -> laravel::Result<()> {
    let fake = Arc::new(FakeEmbedder::default());
    app.swap_as(Arc::clone(&fake) as Arc<dyn Embedder>);

    let team = Team::factory().create().await?;

    let checkout = Incident::factory()
        .for_team(team.id)
        .state(|incident, _| incident.title("Checkout failures").summary(""))
        .create()
        .await?;
    let search = Incident::factory()
        .for_team(team.id)
        .state(|incident, _| incident.title("Search slowness").summary(""))
        .create()
        .await?;

    let results = Incident::search("checkout problems").semantic().limit(2).get().await?;

    assert_eq!(results.first().map(|incident| incident.id), Some(checkout.id));
    assert!(!results.iter().any(|incident| incident.id == search.id));

    let calls = fake.calls.lock().expect("fake embedder lock").clone();
    assert!(calls.iter().any(|text| text.contains("Checkout failures")));
    assert!(calls.iter().any(|text| text == "checkout problems"));

    Ok(())
}
