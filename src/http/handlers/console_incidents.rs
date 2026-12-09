use laravel::errors::Status;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::actions;
use crate::models::{
    AuditEvent, Delivery, Impact, Incident, IncidentPolicy, IncidentService, IncidentStatus, IncidentUpdate,
    Membership, Postmortem, Service, ServiceStatus, Team, User,
};

#[derive(Debug, thiserror::Error, Status)]
#[error("You do not belong to a team yet.")]
#[status(404)]
pub struct NoTeam;

#[derive(serde::Serialize)]
pub struct AffectedService {
    pub service_id: i64,
    pub name: String,
    pub status: ServiceStatus,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewIncident {
    #[validate(required, max_length(255))]
    pub title: String,
    pub impact: Impact,
    #[validate(max_length(2000))]
    pub summary: Option<String>,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    let (team, membership) = current_team(&user).await?;

    let incidents = Incident::query()
        .filter(Incident::team_id.eq(team.id))
        .order_by(Incident::started_at.desc())
        .limit(50)
        .get()
        .await?;

    Ok(inertia::render(
        "Incidents/Index",
        props! {
            team,
            incidents,
            can_update => membership.role.can_update_incidents(),
        },
    ))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    let (team, membership) = current_team(&user).await?;
    user.authorize(IncidentPolicy::create, &team).await?;

    Ok(inertia::render(
        "Incidents/Create",
        props! {
            team,
            can_update => membership.role.can_update_incidents(),
        },
    ))
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<NewIncident>) -> laravel::Result<Redirect> {
    let (team, _membership) = current_team(&user).await?;
    user.authorize(IncidentPolicy::create, &team).await?;

    let mut incident = actions::incidents::declare(&team, &input.title, input.impact).await?;

    if let Some(summary) = input.summary.filter(|summary| !summary.trim().is_empty()) {
        update!(incident { summary }).await?;
    }

    Ok(Redirect::to(format!("/app/incidents/{}", incident.id)))
}

pub async fn show(user: Authenticated<User>, incident: Incident) -> laravel::Result<Page> {
    user.authorize(IncidentPolicy::view, &incident).await?;

    let (team, membership) = current_team(&user).await?;
    let updates = IncidentUpdate::query()
        .filter(IncidentUpdate::incident_id.eq(incident.id))
        .order_by(IncidentUpdate::published_at.desc())
        .get()
        .await?;

    let update_ids: Vec<i64> = updates.iter().map(|update| update.id).collect();
    let audit_events: Vec<AuditEvent> = AuditEvent::query()
        .filter(AuditEvent::team_id.eq(team.id))
        .order_by(AuditEvent::created_at.desc())
        .limit(100)
        .get()
        .await?
        .into_iter()
        .filter(|event| match event.subject_type.as_str() {
            "incident" => event.subject_id == incident.id,
            "incident_update" => update_ids.contains(&event.subject_id),
            _ => false,
        })
        .collect();

    let deliveries: Vec<Delivery> = if update_ids.is_empty() {
        Vec::new()
    } else {
        Delivery::query()
            .filter(Delivery::incident_update_id.is_in(&update_ids))
            .order_by(Delivery::id.desc())
            .get()
            .await?
    };

    let services = Service::query()
        .filter(Service::team_id.eq(team.id))
        .order_by(Service::position.asc())
        .get()
        .await?;

    let impacts = IncidentService::query()
        .filter(IncidentService::incident_id.eq(incident.id))
        .get()
        .await?;

    let affected_services: Vec<AffectedService> = impacts
        .iter()
        .filter_map(|impact| {
            services
                .iter()
                .find(|service| service.id == impact.service_id)
                .map(|service| AffectedService {
                    service_id: service.id,
                    name: service.name.clone(),
                    status: impact.status,
                })
        })
        .collect();

    let postmortem = Postmortem::query()
        .filter(Postmortem::incident_id.eq(incident.id))
        .first()
        .await?;

    let similar = Incident::search(incident.title.as_str())
        .filter(Incident::team_id.eq(team.id))
        .filter(Incident::id.ne(incident.id))
        .semantic()
        .limit(5)
        .get()
        .await?;

    let statuses: Vec<&'static str> = [
        IncidentStatus::Investigating,
        IncidentStatus::Identified,
        IncidentStatus::Monitoring,
        IncidentStatus::Resolved,
    ]
    .into_iter()
    .filter(|status| incident.status.can_transition_to(*status))
    .map(IncidentStatus::as_str)
    .collect();

    Ok(inertia::render(
        "Incidents/Show",
        props! {
            team,
            incident,
            updates,
            audit_events,
            deliveries,
            services,
            affected_services,
            postmortem,
            similar,
            statuses,
            can_update => membership.role.can_update_incidents(),
        },
    ))
}

async fn current_team(user: &User) -> laravel::Result<(Team, Membership)> {
    let membership = Membership::query()
        .filter(Membership::user_id.eq(user.id))
        .order_by(Membership::id.asc())
        .first()
        .await?
        .ok_or(NoTeam)?;

    let team = Team::query()
        .filter(Team::id.eq(membership.team_id))
        .first()
        .await?
        .ok_or(NoTeam)?;

    Ok((team, membership))
}
