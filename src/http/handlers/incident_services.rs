use laravel::prelude::*;

use crate::actions;
use crate::models::{Incident, IncidentPolicy, Service, ServiceStatus, User};

#[laravel::input]
#[validate(authenticated)]
pub struct AddIncidentService {
    pub service_id: i64,
    pub status: ServiceStatus,
}

pub async fn store(
    user: Authenticated<User>,
    incident: Incident,
    Valid(input): Valid<AddIncidentService>,
) -> laravel::Result<Redirect> {
    user.authorize(IncidentPolicy::update, &incident).await?;

    let service = Service::find_or_fail(input.service_id).await?;

    if service.team_id != incident.team_id {
        return Ok(Redirect::to(format!("/app/incidents/{}", incident.id)));
    }

    actions::incidents::set_service_impact(&incident, service.id, input.status, Some(user.id)).await?;

    Ok(Redirect::to(format!("/app/incidents/{}", incident.id)))
}

pub async fn destroy(user: Authenticated<User>, incident: Incident, service: Service) -> laravel::Result<Redirect> {
    user.authorize(IncidentPolicy::update, &incident).await?;

    if service.team_id == incident.team_id {
        actions::incidents::remove_service_impact(&incident, service.id, Some(user.id)).await?;
    }

    Ok(Redirect::to(format!("/app/incidents/{}", incident.id)))
}
