use laravel::cache;
use laravel::errors::Status;
use laravel::model::{create, update};
use laravel::time::Timestamp;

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

    IncidentLifecycle {
        incident_id: incident.id,
    }
    .start()
    .unique(format!("incident.{}.lifecycle", incident.id))
    .await?;

    Ok(incident)
}

pub async fn publish_update(
    mut incident: Incident,
    status: IncidentStatus,
    body: String,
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
        published_at: laravel::now(),
    })
    .await?;

    let resolved_at = status.is_resolved().then(|| laravel::now());

    update!(incident { status, resolved_at }).await?;

    let cache_key = format!("status-page:{}", incident.team_id);
    cache::forget(&cache_key).await?;

    IncidentUpdated {
        team_id: incident.team_id,
        incident_id: incident.id,
        title: incident.title.clone(),
        status,
        impact: incident.impact,
    }
    .dispatch()
    .await?;

    IncidentUpdateFanOut { update_id: update.id }
        .start()
        .unique(format!("incident-update.{}", update.id))
        .await?;

    Ok(update)
}
