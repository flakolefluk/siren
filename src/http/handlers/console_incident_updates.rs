use laravel::prelude::*;

use crate::actions;
use crate::actions::incidents::PublishOptions;
use crate::models::{Incident, IncidentPolicy, IncidentStatus, User};

#[laravel::input]
#[validate(authenticated)]
pub struct ConsoleIncidentUpdate {
    #[validate(required)]
    pub status: IncidentStatus,
    #[validate(required, max_length(2000))]
    pub body: String,
    #[serde(default)]
    pub is_internal: String,
    #[serde(default = "default_true")]
    pub notify_subscribers: String,
}

fn default_true() -> String {
    "true".to_owned()
}

pub async fn store(
    user: Authenticated<User>,
    incident: Incident,
    Valid(input): Valid<ConsoleIncidentUpdate>,
) -> laravel::Result<Redirect> {
    user.authorize(IncidentPolicy::update, &incident).await?;

    actions::incidents::publish_update_with(
        incident.clone(),
        input.status,
        input.body,
        PublishOptions {
            is_internal: input.is_internal == "true",
            notify_subscribers: input.notify_subscribers == "true",
            actor_id: Some(user.id),
        },
    )
    .await?;

    Ok(Redirect::to(format!("/app/incidents/{}", incident.id)))
}
