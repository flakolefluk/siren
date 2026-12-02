use laravel::prelude::*;

use crate::actions;
use crate::models::{Incident, IncidentPolicy, IncidentStatus, IncidentUpdate, User};

#[laravel::input]
#[validate(anyone)]
pub struct StoreIncidentUpdate {
    #[validate(required)]
    pub status: IncidentStatus,
    #[validate(required, max_length(2000))]
    pub body: String,
}

pub async fn store(
    user: Authenticated<User>,
    incident: Incident,
    Valid(input): Valid<StoreIncidentUpdate>,
) -> laravel::Result<Json<IncidentUpdate>> {
    user.authorize(IncidentPolicy::update, &incident).await?;

    let update = actions::incidents::publish_update(incident, input.status, input.body).await?;

    Ok(Json(update))
}
