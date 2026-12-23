use std::sync::{Arc, Mutex};

use app::config::services::Embeddings;
use app::models::{Incident, Team};
use app::services::embeddings::{self, Embedder};
use app::services::relevance::{self, Mode};
use async_trait::async_trait;
use laravel::db::Vector;
use laravel::http::client::{self, Request};
use laravel::testing::prelude::*;
use serde_json::json;

fn opencode_settings() -> Embeddings {
    Embeddings {
        provider: "opencode-go".to_owned(),
        base_url: "https://opencode.ai/inference/go/openai/v1".to_owned(),
        model: "text-embedding-3-small".to_owned(),
        api_key: Some("test-key".to_owned()),
    }
}

#[test]
fn an_unknown_embedding_provider_is_rejected() {
    let section = Embeddings {
        provider: "not-a-provider".to_owned(),
        ..opencode_settings()
    };

    match embeddings::from_config(&section) {
        Ok(_) => panic!("unknown embedding provider was accepted"),
        Err(error) => assert!(error.to_string().contains("unknown embedding provider")),
    }
}

#[test]
fn opencode_go_requires_an_api_key() {
    let section = Embeddings {
        api_key: None,
        ..opencode_settings()
    };

    match embeddings::from_config(&section) {
        Ok(_) => panic!("opencode-go accepted a missing api key"),
        Err(error) => assert!(error.to_string().contains("OPENCODE_API_KEY")),
    }
}

#[laravel::test]
async fn opencode_go_embeddings_send_the_request_and_parse_vectors(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with("opencode.ai/*", |request: &Request| {
        let inputs = request.data()["input"].as_array().cloned().unwrap_or_default();
        let data: Vec<_> = inputs
            .iter()
            .enumerate()
            .map(|(index, _)| json!({ "index": index, "embedding": vec![0.5_f32; 1536] }))
            .collect();

        json!({ "data": data })
    });

    let embedder = embeddings::from_config(&opencode_settings())?;
    let vectors = embedder
        .embed(vec!["first incident".to_owned(), "second incident".to_owned()])
        .await?;

    assert_eq!(vectors.len(), 2);
    assert_eq!(vectors[0].len(), 1536);
    assert_eq!(vectors[0][0], 0.5);
    assert_eq!(vectors[1][0], 0.5);
    http.assert_sent(|request| {
        request.method() == laravel::http::Method::POST
            && request.url() == "https://opencode.ai/inference/go/openai/v1/embeddings"
            && request.has_header("authorization", "Bearer test-key")
            && request.data()["model"] == "text-embedding-3-small"
            && request.data()["dimensions"] == 1536
            && request.data()["input"]
                .as_array()
                .is_some_and(|inputs| inputs.len() == 2)
    });
    http.assert_sent_count(1);

    Ok(())
}

#[laravel::test]
async fn opencode_go_embeddings_are_batched(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with("opencode.ai/*", |request: &Request| {
        let inputs = request.data()["input"].as_array().cloned().unwrap_or_default();
        let data: Vec<_> = inputs
            .iter()
            .enumerate()
            .map(|(index, _)| json!({ "index": index, "embedding": vec![0.0_f32; 1536] }))
            .collect();

        json!({ "data": data })
    });

    let embedder = embeddings::from_config(&opencode_settings())?;
    let texts: Vec<String> = (0..65).map(|index| format!("incident {index}")).collect();
    let vectors = embedder.embed(texts).await?;

    assert_eq!(vectors.len(), 65);
    http.assert_sent_count(2);

    Ok(())
}

#[laravel::test]
async fn opencode_go_rejects_wrong_dimensions(_app: Application) -> laravel::Result<()> {
    let _http = client::fake().with(
        "opencode.ai/*",
        json!({ "data": [{ "index": 0, "embedding": [0.1_f32, 0.2_f32] }] }),
    );

    let embedder = embeddings::from_config(&opencode_settings())?;
    let error = embedder
        .embed(vec!["incident".to_owned()])
        .await
        .expect_err("wrong dimensions were accepted");

    assert!(error.to_string().contains("dimensions"));

    Ok(())
}

#[laravel::test]
async fn the_hand_labeled_relevance_fixture_evaluates_local_search(_app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let (fixture, ids) = relevance::seed_fixture(team.id).await?;

    let keyword = relevance::evaluate(Mode::Keyword, &fixture, &ids).await?;
    let semantic = relevance::evaluate(Mode::Semantic, &fixture, &ids).await?;
    let hybrid = relevance::evaluate(Mode::Hybrid, &fixture, &ids).await?;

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
