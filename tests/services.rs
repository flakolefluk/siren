use app::models::{Membership, Role, Service, ServiceStatus, Team, User};
use laravel::testing::prelude::*;

async fn member(team_id: i64, role: Role) -> laravel::Result<User> {
    let user = User::factory().create().await?;

    Membership::factory()
        .for_team(team_id)
        .for_user(user.id)
        .state(move |membership, _| membership.role(role))
        .create()
        .await?;

    Ok(user)
}

#[laravel::test]
async fn owners_can_create_and_update_services(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let user = member(team.id, Role::Owner).await?;

    app.post("/app/services")
        .acting_as(&user)
        .form([("name", "Edge cache"), ("status", "operational"), ("position", "2")])
        .await
        .assert_redirect_to("/app/services");

    let service = Service::query()
        .filter(Service::team_id.eq(team.id))
        .first()
        .await?
        .expect("the service was created");

    assert_eq!(service.name, "Edge cache");
    assert_eq!(service.position, 2);

    app.patch(format!("/app/services/{}", service.id))
        .acting_as(&user)
        .form([("name", "Edge cache"), ("status", "major_outage"), ("position", "2")])
        .await
        .assert_redirect_to("/app/services");

    let service = Service::find_or_fail(service.id).await?;
    assert_eq!(service.status, ServiceStatus::MajorOutage);

    app.get(format!("/{}", team.slug))
        .await
        .assert_ok()
        .assert_see("Edge cache")
        .assert_see("major_outage");

    Ok(())
}

#[laravel::test]
async fn services_can_be_grouped_on_the_public_page(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let user = member(team.id, Role::Owner).await?;

    app.post("/app/services")
        .acting_as(&user)
        .form([
            ("name", "Primary database"),
            ("status", "operational"),
            ("position", "0"),
            ("group_name", "Core platform"),
        ])
        .await
        .assert_redirect();

    app.get(format!("/{}", team.slug))
        .await
        .assert_ok()
        .assert_see("Core platform")
        .assert_see("Primary database");

    Ok(())
}

#[laravel::test]
async fn owners_can_delete_services(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let user = member(team.id, Role::Owner).await?;
    let service = Service::factory().for_team(team.id).create().await?;

    app.delete(format!("/app/services/{}", service.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/app/services");

    assert!(Service::find(service.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn the_service_index_lists_team_services(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let user = member(team.id, Role::Viewer).await?;

    Service::factory()
        .for_team(team.id)
        .state(|service, _| service.name("Public API"))
        .create()
        .await?;

    app.get("/app/services")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Services/Index")
        .has_count("services", 1)
        .first("services", |service| service.equals("name", "Public API").etc())
        .equals("can_update", false);

    Ok(())
}

#[laravel::test]
async fn viewers_cannot_create_services(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let user = member(team.id, Role::Viewer).await?;

    app.post("/app/services")
        .acting_as(&user)
        .form([("name", "Nope"), ("status", "operational")])
        .await
        .assert_forbidden();

    Ok(())
}
