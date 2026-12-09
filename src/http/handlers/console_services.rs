use laravel::cache;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use super::console::current_team;
use crate::actions::audit;
use crate::models::{Service, ServicePolicy, ServiceStatus, User};

#[laravel::input]
#[validate(authenticated)]
pub struct ServiceForm {
    #[validate(required, max_length(255))]
    pub name: String,
    pub status: ServiceStatus,
    #[serde(default)]
    pub position: Option<i64>,
    #[serde(default)]
    pub group_name: Option<String>,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    let (team, membership) = current_team(&user).await?;

    let services = Service::query()
        .filter(Service::team_id.eq(team.id))
        .order_by(Service::position.asc())
        .order_by(Service::name.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Services/Index",
        props! {
            team,
            services,
            can_update => membership.role.can_update_incidents(),
        },
    ))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    let (team, _membership) = current_team(&user).await?;
    user.authorize(ServicePolicy::create, &team).await?;

    Ok(inertia::render("Services/Create", props! { team }))
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<ServiceForm>) -> laravel::Result<Redirect> {
    let (team, _membership) = current_team(&user).await?;
    user.authorize(ServicePolicy::create, &team).await?;

    let service = create!(Service {
        team_id: team.id,
        name: input.name,
        status: input.status,
        position: input.position.unwrap_or(0),
        group_name: clean(input.group_name),
    })
    .await?;

    cache::forget(&format!("status-page:{}", team.id)).await?;

    audit::record(
        team.id,
        Some(user.id),
        "service.created",
        "service",
        service.id,
        Some(serde_json::json!({ "name": service.name })),
    )
    .await?;

    Ok(Redirect::to("/app/services"))
}

pub async fn edit(user: Authenticated<User>, service: Service) -> laravel::Result<Page> {
    user.authorize(ServicePolicy::update, &service).await?;

    let (team, _membership) = current_team(&user).await?;

    Ok(inertia::render("Services/Edit", props! { team, service }))
}

pub async fn update(
    user: Authenticated<User>,
    mut service: Service,
    Valid(input): Valid<ServiceForm>,
) -> laravel::Result<Redirect> {
    user.authorize(ServicePolicy::update, &service).await?;

    update!(service {
        name: input.name,
        status: input.status,
        position: input.position.unwrap_or(service.position),
        group_name: clean(input.group_name),
    })
    .await?;

    cache::forget(&format!("status-page:{}", service.team_id)).await?;

    audit::record(
        service.team_id,
        Some(user.id),
        "service.updated",
        "service",
        service.id,
        Some(serde_json::json!({ "name": service.name, "status": service.status })),
    )
    .await?;

    Ok(Redirect::to("/app/services"))
}

pub async fn destroy(user: Authenticated<User>, service: Service) -> laravel::Result<Redirect> {
    user.authorize(ServicePolicy::update, &service).await?;

    let team_id = service.team_id;
    let service_id = service.id;
    let name = service.name.clone();

    Service::query().filter(Service::id.eq(service_id)).delete().await?;

    cache::forget(&format!("status-page:{team_id}")).await?;

    audit::record(
        team_id,
        Some(user.id),
        "service.deleted",
        "service",
        service_id,
        Some(serde_json::json!({ "name": name })),
    )
    .await?;

    Ok(Redirect::to("/app/services"))
}

fn clean(value: Option<String>) -> Option<String> {
    value.filter(|value| !value.trim().is_empty())
}
