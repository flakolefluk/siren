use laravel::cache;
use laravel::errors::Status;
use laravel::model::{create, update};
use laravel::time::Timestamp;

use crate::actions::audit;
use crate::events::IncidentUpdated;
use crate::models::{Impact, Incident, IncidentService, IncidentStatus, IncidentUpdate, Service, ServiceStatus, Team};
use crate::workflows::{IncidentLifecycle, IncidentUpdateFanOut};

#[derive(Debug, thiserror::Error, Status)]
#[error("An incident cannot move from {from:?} to {to:?}")]
#[status(422)]
pub struct InvalidTransition {
    pub from: IncidentStatus,
    pub to: IncidentStatus,
}

#[derive(Clone, Copy, Debug)]
pub struct PublishOptions {
    pub is_internal: bool,
    pub notify_subscribers: bool,
    pub actor_id: Option<i64>,
}

impl Default for PublishOptions {
    fn default() -> Self {
        Self {
            is_internal: false,
            notify_subscribers: true,
            actor_id: None,
        }
    }
}

pub async fn declare(team: &Team, title: &str, impact: Impact) -> laravel::Result<Incident> {
    let incident = create!(Incident {
        team_id: team.id,
        title: title.to_owned(),
        status: IncidentStatus::Investigating,
        impact,
        started_at: laravel::now(),
        resolved_at: None::<Timestamp>,
    })
    .await?;

    let cache_key = format!("status-page:{}", incident.team_id);
    cache::forget(&cache_key).await?;

    audit::record(
        team.id,
        None,
        "incident.declared",
        "incident",
        incident.id,
        Some(serde_json::json!({ "title": title, "impact": impact })),
    )
    .await?;

    IncidentLifecycle {
        incident_id: incident.id,
    }
    .start()
    .unique(format!("incident.{}.lifecycle", incident.id))
    .await?;

    Ok(incident)
}

pub async fn publish_update(
    incident: Incident,
    status: IncidentStatus,
    body: String,
) -> laravel::Result<IncidentUpdate> {
    publish_update_with(incident, status, body, PublishOptions::default()).await
}

pub async fn publish_update_with(
    mut incident: Incident,
    status: IncidentStatus,
    body: String,
    options: PublishOptions,
) -> laravel::Result<IncidentUpdate> {
    if !incident.status.can_transition_to(status) {
        return Err(InvalidTransition {
            from: incident.status,
            to: status,
        }
        .into());
    }

    let update = create!(IncidentUpdate {
        incident_id: incident.id,
        status,
        body,
        is_internal: options.is_internal,
        notify_subscribers: options.notify_subscribers,
        published_at: laravel::now(),
    })
    .await?;

    let resolved_at = status.is_resolved().then(|| laravel::now());

    update!(incident { status, resolved_at }).await?;

    if status.is_resolved() {
        restore_service_statuses(&incident).await?;
    }

    let cache_key = format!("status-page:{}", incident.team_id);
    cache::forget(&cache_key).await?;

    audit::record(
        incident.team_id,
        options.actor_id,
        "incident.update_published",
        "incident_update",
        update.id,
        Some(serde_json::json!({
            "incident_id": incident.id,
            "status": status,
            "impact": incident.impact,
            "internal": options.is_internal,
            "notify_subscribers": options.notify_subscribers,
        })),
    )
    .await?;

    if options.is_internal {
        return Ok(update);
    }

    IncidentUpdated {
        team_id: incident.team_id,
        incident_id: incident.id,
        title: incident.title.clone(),
        status,
        impact: incident.impact,
    }
    .dispatch()
    .await?;

    if options.notify_subscribers {
        IncidentUpdateFanOut { update_id: update.id }
            .start()
            .unique(format!("incident-update.{}", update.id))
            .await?;
    }

    Ok(update)
}

pub async fn set_service_impact(
    incident: &Incident,
    service_id: i64,
    status: ServiceStatus,
    actor_id: Option<i64>,
) -> laravel::Result<IncidentService> {
    let incident_service = match IncidentService::query()
        .filter(IncidentService::incident_id.eq(incident.id))
        .filter(IncidentService::service_id.eq(service_id))
        .first()
        .await?
    {
        Some(mut incident_service) => {
            update!(incident_service { status }).await?;
            incident_service
        }
        None => {
            create!(IncidentService {
                incident_id: incident.id,
                service_id,
                status,
            })
            .await?
        }
    };

    let mut service = Service::find_or_fail(service_id).await?;
    update!(service { status }).await?;

    let cache_key = format!("status-page:{}", incident.team_id);
    cache::forget(&cache_key).await?;

    audit::record(
        incident.team_id,
        actor_id,
        "incident.service_affected",
        "incident_service",
        incident_service.id,
        Some(serde_json::json!({
            "incident_id": incident.id,
            "service_id": service_id,
            "status": status,
        })),
    )
    .await?;

    Ok(incident_service)
}

pub async fn remove_service_impact(incident: &Incident, service_id: i64, actor_id: Option<i64>) -> laravel::Result<()> {
    IncidentService::query()
        .filter(IncidentService::incident_id.eq(incident.id))
        .filter(IncidentService::service_id.eq(service_id))
        .delete()
        .await?;

    let mut service = Service::find_or_fail(service_id).await?;
    update!(service {
        status: ServiceStatus::Operational
    })
    .await?;

    let cache_key = format!("status-page:{}", incident.team_id);
    cache::forget(&cache_key).await?;

    audit::record(
        incident.team_id,
        actor_id,
        "incident.service_cleared",
        "incident_service",
        incident.id,
        Some(serde_json::json!({
            "incident_id": incident.id,
            "service_id": service_id,
        })),
    )
    .await?;

    Ok(())
}

async fn restore_service_statuses(incident: &Incident) -> laravel::Result<()> {
    let impacts = IncidentService::query()
        .filter(IncidentService::incident_id.eq(incident.id))
        .get()
        .await?;

    for impact in impacts {
        let mut service = Service::find_or_fail(impact.service_id).await?;
        update!(service {
            status: ServiceStatus::Operational
        })
        .await?;
    }

    Ok(())
}
