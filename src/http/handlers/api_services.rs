use laravel::prelude::*;

use super::console::current_team;
use crate::models::{Service, User};

pub async fn index(user: Authenticated<User>) -> laravel::Result<Json<Vec<Service>>> {
    let (team, _membership) = current_team(&user).await?;

    let services = Service::query()
        .filter(Service::team_id.eq(team.id))
        .order_by(Service::position.asc())
        .order_by(Service::name.asc())
        .get()
        .await?;

    Ok(Json(services))
}
