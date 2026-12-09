use laravel::prelude::*;

use crate::actions;
use crate::models::{Incident, IncidentPolicy, User};

#[laravel::input]
#[validate(authenticated)]
pub struct SavePostmortem {
    #[validate(required, max_length(50000))]
    pub body: String,
    #[serde(default)]
    pub submit_for_review: Option<String>,
}

pub async fn store(
    user: Authenticated<User>,
    incident: Incident,
    Valid(input): Valid<SavePostmortem>,
) -> laravel::Result<Redirect> {
    user.authorize(IncidentPolicy::update, &incident).await?;

    actions::postmortems::save(
        &incident,
        Some(user.id),
        &input.body,
        input.submit_for_review.as_deref() == Some("true"),
    )
    .await?;

    Ok(Redirect::to(format!("/app/incidents/{}", incident.id)))
}

pub async fn publish(user: Authenticated<User>, incident: Incident) -> laravel::Result<Redirect> {
    user.authorize(IncidentPolicy::update, &incident).await?;

    actions::postmortems::publish(&incident, Some(user.id)).await?;

    Ok(Redirect::to(format!("/app/incidents/{}", incident.id)))
}
