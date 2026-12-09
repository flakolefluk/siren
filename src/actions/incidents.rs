use laravel::cache;
use laravel::errors::Status;
use laravel::model::{create, update};
use laravel::time::Timestamp;

use crate::actions::audit;
use crate::events::IncidentUpdated;
use crate::models::{Impact, Incident, IncidentStatus, IncidentUpdate, Team};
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
