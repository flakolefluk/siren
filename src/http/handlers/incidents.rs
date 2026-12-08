use laravel::prelude::*;

use crate::models::{Incident, IncidentPolicy, User};

pub async fn show(user: Authenticated<User>, incident: Incident) -> laravel::Result<Json<Incident>> {
    user.authorize(IncidentPolicy::view, &incident).await?;

    Ok(Json(incident))
}
