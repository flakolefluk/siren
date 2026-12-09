use app::actions;
use app::models::{Incident, IncidentService, IncidentStatus, Membership, Role, Service, ServiceStatus, Team, User};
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
async fn adding_a_service_impact_updates_the_pivot_and_service_status(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let user = member(team.id, Role::Owner).await?;
    let service = Service::factory().for_team(team.id).create().await?;
    let incident = Incident::factory().for_team(team.id).create().await?;

    app.post(format!("/app/incidents/{}/services", incident.id))
        .acting_as(&user)
        .form([
            ("service_id", service.id.to_string().as_str()),
            ("status", "major_outage"),
        ])
        .await
        .assert_redirect();

    let impact = IncidentService::query()
        .filter(IncidentService::incident_id.eq(incident.id))
        .first()
        .await?
        .expect("the service impact was stored");

    assert_eq!(impact.service_id, service.id);
    assert_eq!(impact.status, ServiceStatus::MajorOutage);

    let service = Service::find_or_fail(service.id).await?;
    assert_eq!(service.status, ServiceStatus::MajorOutage);

    Ok(())
}

#[laravel::test]
async fn resolving_an_incident_restores_affected_services(_app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let service = Service::factory().for_team(team.id).create().await?;
    let incident = Incident::factory().for_team(team.id).create().await?;

    actions::incidents::set_service_impact(&incident, service.id, ServiceStatus::Degraded, None).await?;

    actions::incidents::publish_update(incident, IncidentStatus::Resolved, "Back to normal.".to_owned()).await?;

    let service = Service::find_or_fail(service.id).await?;
    assert_eq!(service.status, ServiceStatus::Operational);

    Ok(())
}

#[laravel::test]
async fn the_public_incident_page_lists_affected_services(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let service = Service::factory()
        .for_team(team.id)
        .state(|service, _| service.name("Payments API"))
        .create()
        .await?;
    let incident = Incident::factory().for_team(team.id).create().await?;

    actions::incidents::set_service_impact(&incident, service.id, ServiceStatus::Degraded, None).await?;

    app.get(format!("/{}/incidents/{}", team.slug, incident.id))
        .await
        .assert_ok()
        .assert_see("Payments API")
        .assert_see("degraded");

    Ok(())
}

#[laravel::test]
async fn another_teams_service_cannot_be_attached(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let other_team = Team::factory().create().await?;
    let user = member(team.id, Role::Owner).await?;
    let service = Service::factory().for_team(other_team.id).create().await?;
    let incident = Incident::factory().for_team(team.id).create().await?;

    app.post(format!("/app/incidents/{}/services", incident.id))
        .acting_as(&user)
        .form([("service_id", service.id.to_string().as_str()), ("status", "degraded")])
        .await
        .assert_redirect();

    let count = IncidentService::query()
        .filter(IncidentService::incident_id.eq(incident.id))
        .count()
        .await?;
    assert_eq!(count, 0);

    Ok(())
}

#[laravel::test]
async fn viewers_cannot_change_service_impact(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let user = member(team.id, Role::Viewer).await?;
    let service = Service::factory().for_team(team.id).create().await?;
    let incident = Incident::factory().for_team(team.id).create().await?;

    app.post(format!("/app/incidents/{}/services", incident.id))
        .acting_as(&user)
        .form([("service_id", service.id.to_string().as_str()), ("status", "degraded")])
        .await
        .assert_forbidden();

    Ok(())
}
