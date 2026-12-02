use laravel::cache;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::view::View;
use serde::{Deserialize, Serialize};

use crate::models::{Impact, Incident, IncidentStatus, Service, ServiceStatus, Team};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StatusPageSnapshot {
    pub team_name: String,
    pub services: Vec<StatusPageService>,
    pub incidents: Vec<StatusPageIncident>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StatusPageService {
    pub name: String,
    pub status: ServiceStatus,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StatusPageIncident {
    pub id: i64,
    pub title: String,
    pub status: IncidentStatus,
    pub impact: Impact,
    pub started_at: Timestamp,
}

pub async fn show(team: Team) -> laravel::Result<View> {
    let team_id = team.id;
    let team_name = team.name.clone();

    let cache_key = format!("status-page:{team_id}");
    let snapshot: StatusPageSnapshot = cache::remember(&cache_key, 10.seconds(), async move || {
        build_snapshot(team_id, team_name).await
    })
    .await?;

    Ok(view("status_page", data! { snapshot }).with_headers([
        (
            "cache-control",
            "public, max-age=10, s-maxage=10, stale-while-revalidate=60",
        ),
        ("x-content-type-options", "nosniff"),
    ]))
}

async fn build_snapshot(team_id: i64, team_name: String) -> laravel::Result<StatusPageSnapshot> {
    let services = Service::query()
        .filter(Service::team_id.eq(team_id))
        .order_by(Service::position.asc())
        .order_by(Service::name.asc())
        .get()
        .await?
        .into_iter()
        .map(|service| StatusPageService {
            name: service.name,
            status: service.status,
        })
        .collect();

    let incidents = Incident::query()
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
        })
        .collect();

    Ok(StatusPageSnapshot {
        team_name,
        services,
        incidents,
    })
}
