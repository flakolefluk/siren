use laravel::cache;
use laravel::feature;
use laravel::http::sse::EventStream;
use laravel::prelude::*;
use laravel::task;
use laravel::time::{Timestamp, ToSpan};
use laravel::view::{Html, View};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::features;
use crate::http::handlers::welcome;
use crate::models::{
    Impact, Incident, IncidentService, IncidentStatus, IncidentUpdate, Postmortem, PostmortemStatus, Service,
    ServiceStatus, Team,
};

/// The team shown at `/`: `SIREN_DEFAULT_TEAM` when set, otherwise the first team.
pub async fn default_team() -> laravel::Result<Option<Team>> {
    if let Ok(slug) = std::env::var("SIREN_DEFAULT_TEAM") {
        let slug = slug.trim();
        if !slug.is_empty() {
            return Team::query().filter(Team::slug.eq(slug)).first().await;
        }
    }

    Team::query().order_by(Team::id.asc()).first().await
}

/// Canonical URL for a team's status page: `/` for the default team, `/{slug}` otherwise.
pub async fn team_path(team: &Team) -> laravel::Result<String> {
    let is_default = default_team().await?.is_some_and(|default| default.id == team.id);

    Ok(if is_default {
        "/".to_owned()
    } else {
        format!("/{}", team.slug)
    })
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StatusPageSnapshot {
    pub slug: String,
    pub team_name: String,
    pub accent_color: String,
    pub logo_url: Option<String>,
    pub support_url: Option<String>,
    pub version: String,
    pub services: Vec<StatusPageService>,
    pub groups: Vec<StatusPageServiceGroup>,
    pub ungrouped: Vec<StatusPageService>,
    pub incidents: Vec<StatusPageIncident>,
    pub history: Vec<StatusPageIncident>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StatusPageService {
    pub id: i64,
    pub name: String,
    pub status: ServiceStatus,
    pub group_name: Option<String>,
    pub updated_at: Timestamp,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StatusPageServiceGroup {
    pub name: String,
    pub services: Vec<StatusPageService>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StatusPageIncident {
    pub id: i64,
    pub title: String,
    pub status: IncidentStatus,
    pub impact: Impact,
    pub started_at: Timestamp,
    pub resolved_at: Option<Timestamp>,
    pub updated_at: Timestamp,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StatusPageAffectedService {
    pub name: String,
    pub status: ServiceStatus,
}

impl StatusPageIncident {
    fn from_incident(incident: Incident) -> Self {
        Self {
            id: incident.id,
            title: incident.title,
            status: incident.status,
            impact: incident.impact,
            started_at: incident.started_at,
            resolved_at: incident.resolved_at,
            updated_at: incident.updated_at,
        }
    }
}

/// Public status page for the default team at `/`.
pub async fn home(request: Request) -> laravel::Result<Response> {
    match default_team().await? {
        Some(team) => render_show(team, request, "").await,
        None => Ok(welcome::show().await.into_response()),
    }
}

/// Public status page for one explicit team at `/{team}`.
pub async fn show(team: Team, request: Request) -> laravel::Result<Response> {
    let base_path = format!("/{}", team.slug);
    render_show(team, request, &base_path).await
}

async fn render_show(team: Team, request: Request, base_path: &str) -> laravel::Result<Response> {
    laravel::context::add("team_id", team.id);
    let snapshot = snapshot(&team).await?;
    let etag = format!("\"{}\"", snapshot.version);

    if request.header("if-none-match").is_some_and(|value| value == etag) {
        return Ok(StatusCode::NOT_MODIFIED.into_response());
    }

    let sms_enabled = feature::active(features::sms_notifications).await?;
    let home_path = if base_path.is_empty() { "/" } else { base_path };

    Ok(view(
        "status_page",
        data! {
            snapshot,
            sms_enabled,
            base_path,
            home_path
        },
    )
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

/// Incident detail for the default team at `/incidents/{incident}`.
pub async fn home_incident(incident: Incident) -> laravel::Result<Response> {
    match default_team().await? {
        Some(team) => render_incident(team, incident, "").await,
        None => Ok((StatusCode::NOT_FOUND, "No status page configured").into_response()),
    }
}

/// Incident detail for an explicit team at `/{team}/incidents/{incident}`.
pub async fn incident(team: Team, incident: Incident) -> laravel::Result<Response> {
    let base_path = format!("/{}", team.slug);
    render_incident(team, incident, &base_path).await
}

async fn render_incident(team: Team, incident: Incident, base_path: &str) -> laravel::Result<Response> {
    laravel::context::add("team_id", team.id);

    if incident.team_id != team.id {
        return Ok(StatusCode::NOT_FOUND.into_response());
    }

    let updates = IncidentUpdate::query()
        .filter(IncidentUpdate::incident_id.eq(incident.id))
        .filter(IncidentUpdate::is_internal.eq(false))
        .order_by(IncidentUpdate::published_at.asc())
        .get()
        .await?;

    let impacts = IncidentService::query()
        .filter(IncidentService::incident_id.eq(incident.id))
        .get()
        .await?;

    let services = Service::query().filter(Service::team_id.eq(team.id)).get().await?;

    let affected_services: Vec<StatusPageAffectedService> = impacts
        .iter()
        .filter_map(|impact| {
            services
                .iter()
                .find(|service| service.id == impact.service_id)
                .map(|service| StatusPageAffectedService {
                    name: service.name.clone(),
                    status: impact.status,
                })
        })
        .collect();

    let postmortem = Postmortem::query()
        .filter(Postmortem::incident_id.eq(incident.id))
        .filter(Postmortem::status.eq(PostmortemStatus::Published))
        .first()
        .await?;

    let home_path = if base_path.is_empty() { "/" } else { base_path };
    let page = view(
        "incident",
        data! {
            slug => team.slug,
            team_name => team.name,
            accent_color => team.accent_color,
            logo_url => team.logo_url,
            support_url => team.support_url,
            has_postmortem => postmortem.is_some(),
            incident,
            updates,
            affected_services,
            base_path,
            home_path
        },
    )
    .with_header("cache-control", "no-store");

    let page = match postmortem {
        Some(postmortem) => page.with_html("postmortem", Html::raw(postmortem.html)),
        None => page,
    };

    Ok(page.into_response())
}

/// Atom feed for the default team's incidents at `/feed`.
pub async fn home_feed() -> Response {
    match default_team().await {
        Ok(Some(team)) => match feed_page(team, "").await {
            Ok(view) => view.into_response(),
            Err(error) => error.into_response(),
        },
        Ok(None) => (StatusCode::NOT_FOUND, "No status page configured").into_response(),
        Err(error) => error.into_response(),
    }
}

/// Atom feed for an explicit team at `/{team}/feed`.
pub async fn feed(team: Team) -> laravel::Result<View> {
    let base_path = format!("/{}", team.slug);
    feed_page(team, &base_path).await
}

async fn feed_page(team: Team, base_path: &str) -> laravel::Result<View> {
    laravel::context::add("team_id", team.id);
    let snapshot = snapshot(&team).await?;

    Ok(view("status_feed", data! { snapshot, base_path })
        .with_header("content-type", "application/atom+xml; charset=utf-8"))
}

/// JSON version for the default team's status page at `/status-version`.
pub async fn home_version() -> Response {
    match default_team().await {
        Ok(Some(team)) => version(team).await.into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, "No status page configured").into_response(),
        Err(error) => error.into_response(),
    }
}

/// JSON version for an explicit team's status page at `/{team}/status-version`.
pub async fn version(team: Team) -> laravel::Result<Response> {
    laravel::context::add("team_id", team.id);
    let snapshot = snapshot(&team).await?;

    Ok(Json(json!({ "version": snapshot.version }))
        .with_header("cache-control", "no-store")
        .into_response())
}

#[laravel::query]
pub struct EventsQuery {
    #[serde(default)]
    pub once: Option<String>,
}

/// SSE version stream for the default team's status page at `/events`.
pub async fn home_events(Query(query): Query<EventsQuery>) -> Response {
    match default_team().await {
        Ok(Some(team)) => events(team, Query(query)).await.into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, "No status page configured").into_response(),
        Err(error) => error.into_response(),
    }
}

pub async fn events(team: Team, Query(query): Query<EventsQuery>) -> EventStream {
    laravel::context::add("team_id", team.id);
    let team_id = team.id;
    let once = query.once.is_some();

    EventStream::channel(async move |sender| {
        let mut version = build_snapshot(team_id).await?.version;
        sender.send(Json(json!({ "version": version }))).await?;

        if once {
            return Ok(());
        }

        loop {
            task::sleep(5.seconds()).await;

            let next = build_snapshot(team_id).await?.version;

            if next != version {
                version = next;
                sender.send(Json(json!({ "version": version }))).await?;
            }
        }
    })
}

async fn snapshot(team: &Team) -> laravel::Result<StatusPageSnapshot> {
    let cache_key = format!("status-page:{}", team.id);
    let team_id = team.id;

    let snapshot: StatusPageSnapshot =
        cache::remember(&cache_key, 10.seconds(), async move || build_snapshot(team_id).await).await?;

    Ok(StatusPageSnapshot {
        slug: team.slug.clone(),
        team_name: team.name.clone(),
        accent_color: team.accent_color.clone(),
        logo_url: team.logo_url.clone(),
        support_url: team.support_url.clone(),
        ..snapshot
    })
}

async fn build_snapshot(team_id: i64) -> laravel::Result<StatusPageSnapshot> {
    let services: Vec<StatusPageService> = Service::query()
        .filter(Service::team_id.eq(team_id))
        .order_by(Service::position.asc())
        .order_by(Service::name.asc())
        .get()
        .await?
        .into_iter()
        .map(|service| StatusPageService {
            id: service.id,
            name: service.name,
            status: service.status,
            group_name: service.group_name,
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
        .map(StatusPageIncident::from_incident)
        .collect();

    let history: Vec<StatusPageIncident> = Incident::query()
        .filter(Incident::team_id.eq(team_id))
        .filter(Incident::resolved_at.is_not_null())
        .order_by(Incident::resolved_at.desc())
        .limit(20)
        .get()
        .await?
        .into_iter()
        .map(StatusPageIncident::from_incident)
        .collect();

    let mut groups: Vec<StatusPageServiceGroup> = Vec::new();
    let mut ungrouped: Vec<StatusPageService> = Vec::new();

    for service in &services {
        match &service.group_name {
            Some(name) => {
                if let Some(group) = groups.iter_mut().find(|group| &group.name == name) {
                    group.services.push(service.clone());
                } else {
                    groups.push(StatusPageServiceGroup {
                        name: name.clone(),
                        services: vec![service.clone()],
                    });
                }
            }
            None => ungrouped.push(service.clone()),
        }
    }

    let version = services
        .iter()
        .map(|service| service.updated_at)
        .chain(incidents.iter().map(|incident| incident.updated_at))
        .chain(history.iter().map(|incident| incident.updated_at))
        .max()
        .map(|updated_at| format!("{updated_at:?}"))
        .unwrap_or_else(|| team_id.to_string());

    Ok(StatusPageSnapshot {
        slug: String::new(),
        team_name: String::new(),
        accent_color: "#2563eb".to_owned(),
        logo_url: None,
        support_url: None,
        version,
        services,
        groups,
        ungrouped,
        incidents,
        history,
    })
}
