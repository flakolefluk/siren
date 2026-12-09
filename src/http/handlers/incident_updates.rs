use laravel::prelude::*;

use crate::actions;
use crate::actions::incidents::PublishOptions;
use crate::models::{Incident, IncidentPolicy, IncidentStatus, IncidentUpdate, User};

#[laravel::input]
#[validate(anyone)]
pub struct StoreIncidentUpdate {
    #[validate(required)]
    pub status: IncidentStatus,
    #[validate(required, max_length(2000))]
    pub body: String,
    #[serde(default)]
    pub is_internal: bool,
    #[serde(default)]
    pub notify_subscribers: Option<bool>,
}

pub async fn store(
    user: Authenticated<User>,
    incident: Incident,
    Valid(input): Valid<StoreIncidentUpdate>,
) -> laravel::Result<Json<IncidentUpdate>> {
    user.authorize(IncidentPolicy::update, &incident).await?;

    let update = actions::incidents::publish_update_with(
        incident,
        input.status,
        input.body,
        PublishOptions {
            is_internal: input.is_internal,
            notify_subscribers: input.notify_subscribers.unwrap_or(true),
            actor_id: Some(user.id),
        },
    )
    .await?;

    Ok(Json(update))
}
