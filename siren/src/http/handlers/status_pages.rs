use laravel::prelude::*;
use laravel::view::View;

use crate::models::{Incident, Service, Team};

pub async fn show(team: Team) -> laravel::Result<View> {
    let services = Service::query()
        .filter(Service::team_id.eq(team.id))
        .order_by(Service::position.asc())
        .order_by(Service::name.asc())
        .get()
        .await?;

    let incidents = Incident::query()
        .filter(Incident::team_id.eq(team.id))
        .filter(Incident::resolved_at.is_null())
        .order_by(Incident::started_at.desc())
        .get()
        .await?;

    Ok(view("status_page", data! { team, services, incidents }))
}
