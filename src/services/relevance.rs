use std::collections::HashMap;

use serde::Deserialize;

use crate::models::Incident;

const FIXTURE: &str = include_str!("../../tests/fixtures/search_relevance.json");

#[derive(Deserialize)]
pub struct RelevanceFixture {
    pub incidents: Vec<FixtureIncident>,
    pub queries: Vec<FixtureQuery>,
}

#[derive(Deserialize)]
pub struct FixtureIncident {
    pub slug: String,
    pub title: String,
    pub summary: String,
}

#[derive(Deserialize)]
pub struct FixtureQuery {
    pub query: String,
    pub relevant: Vec<String>,
}

#[derive(Clone, Copy, Debug)]
pub enum Mode {
    Keyword,
    Semantic,
    Hybrid,
}

impl Mode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Keyword => "keyword",
            Self::Semantic => "semantic",
            Self::Hybrid => "hybrid",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Metrics {
    pub recall_at_3: f64,
    pub mrr: f64,
}

pub fn fixture() -> laravel::Result<RelevanceFixture> {
    serde_json::from_str(FIXTURE).map_err(|error| laravel::Error::msg(format!("invalid relevance fixture: {error}")))
}

pub async fn seed_fixture(team_id: i64) -> laravel::Result<(RelevanceFixture, HashMap<String, i64>)> {
    let fixture = fixture()?;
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

pub async fn evaluate(mode: Mode, fixture: &RelevanceFixture, ids: &HashMap<String, i64>) -> laravel::Result<Metrics> {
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
