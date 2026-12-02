use laravel::cache;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Impact, Incident, IncidentStatus, Service, ServiceStatus, Team};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StatusPageSnapshot {
    pub team_name: String,
    pub version: String,
    pub services: Vec<StatusPageService>,
    pub incidents: Vec<StatusPageIncident>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StatusPageService {
    pub name: String,
    pub status: ServiceStatus,
    pub updated_at: Timestamp,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StatusPageIncident {
    pub id: i64,
    pub title: String,
    pub status: IncidentStatus,
    pub impact: Impact,
    pub started_at: Timestamp,
    pub updated_at: Timestamp,
}

pub async fn show(team: Team, request: Request) -> laravel::Result<Response> {
    let team_id = team.id;
    let team_name = team.name.clone();

    let cache_key = format!("status-page:{team_id}");
    let snapshot: StatusPageSnapshot = cache::remember(&cache_key, 10.seconds(), async move || {
        build_snapshot(team_id, team_name).await
    })
    .await?;

    let etag = format!("\"{}\"", snapshot.version);

    if request.header("if-none-match").is_some_and(|value| value == etag) {
        return Ok(StatusCode::NOT_MODIFIED.into_response());
    }

    Ok(view("status_page", data! { snapshot })
        .with_header("etag", etag)
        .with_headers([
            (
                "cache-control",
                "public, max-age=10, s-maxage=10, stale-while-revalidate=60",
            ),
            ("x-content-type-options", "nosniff"),
        ])
        .into_response())
}

async fn build_snapshot(team_id: i64, team_name: String) -> laravel::Result<StatusPageSnapshot> {
    let services: Vec<StatusPageService> = Service::query()
        .filter(Service::team_id.eq(team_id))
        .order_by(Service::position.asc())
        .order_by(Service::name.asc())
        .get()
        .await?
        .into_iter()
        .map(|service| StatusPageService {
            name: service.name,
            status: service.status,
            updated_at: service.updated_at,
        })
        .collect();

    let incidents: Vec<StatusPageIncident> = Incident::query()
        .filter(Incident::team_id.eq(team_id))
        .filter(Incident::resolved_at.is_null())
        .order_by(Incident::started_at.desc())
        .get()
        .await?
        .into_iter()
        .map(|incident| StatusPageIncident {
            id: incident.id,
            title: incident.title,
            status: incident.status,
            impact: incident.impact,
            started_at: incident.started_at,
            updated_at: incident.updated_at,
        })
        .collect();

    let version = services
        .iter()
        .map(|service| service.updated_at)
        .chain(incidents.iter().map(|incident| incident.updated_at))
        .max()
        .map(|updated_at| format!("{updated_at:?}"))
        .unwrap_or_else(|| team_id.to_string());

    Ok(StatusPageSnapshot {
        team_name,
        version,
        services,
        incidents,
    })
}
