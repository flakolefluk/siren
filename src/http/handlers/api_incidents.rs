use laravel::model::update;
use laravel::prelude::*;

use super::console::current_team;
use super::console_incidents::NewIncident;
use crate::actions;
use crate::models::{Incident, IncidentPolicy, User};

pub async fn index(user: Authenticated<User>) -> laravel::Result<Json<Vec<Incident>>> {
    let (team, _membership) = current_team(&user).await?;

    let incidents = Incident::query()
        .filter(Incident::team_id.eq(team.id))
        .order_by(Incident::started_at.desc())
        .limit(100)
        .get()
        .await?;

    Ok(Json(incidents))
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<NewIncident>) -> laravel::Result<Json<Incident>> {
    let (team, _membership) = current_team(&user).await?;
    user.authorize(IncidentPolicy::create, &team).await?;

    let mut incident = actions::incidents::declare(&team, &input.title, input.impact).await?;

    if let Some(summary) = input.summary.filter(|summary| !summary.trim().is_empty()) {
        update!(incident { summary }).await?;
    }

    Ok(Json(incident))
}
