use app::models::{Incident, IncidentStatus, Service, Team};
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_public_page_lists_services_and_active_incidents(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;

    Service::factory()
        .for_team(team.id)
        .state(|service, _| service.name("Public API"))
        .create()
        .await?;

    Incident::factory()
        .for_team(team.id)
        .state(|incident, _| incident.title("Elevated database latency"))
        .create()
        .await?;

    Incident::factory()
        .for_team(team.id)
        .resolved()
        .state(|incident, _| incident.title("Resolved maintenance window"))
        .create()
        .await?;

    app.get(format!("/{}", team.slug))
        .await
        .assert_ok()
        .assert_see("Public API")
        .assert_see("Elevated database latency")
        .assert_see("Past incidents")
        .assert_see("Resolved maintenance window");

    let response = app.get(format!("/{}", team.slug)).await;
    response.assert_ok();
    let etag = response.header("etag").expect("the status page has an ETag").to_owned();
    assert!(
        response
            .header("cache-control")
            .is_some_and(|value| value.contains("stale-while-revalidate"))
    );

    app.get(format!("/{}", team.slug))
        .header("if-none-match", &etag)
        .await
        .assert_status(304);

    Ok(())
}

#[laravel::test]
async fn the_public_page_has_an_sse_fallback(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;

    app.get(format!("/{}/events?once=1", team.slug))
        .await
        .assert_ok()
        .assert_see("update")
        .assert_see("version");

    Ok(())
}

#[laravel::test]
async fn an_unknown_team_returns_not_found(app: Application) {
    app.get("/does-not-exist").await.assert_not_found();
}

#[laravel::test]
fn incident_status_transitions_are_explicit() {
    assert!(IncidentStatus::Investigating.can_transition_to(IncidentStatus::Identified));
    assert!(IncidentStatus::Monitoring.can_transition_to(IncidentStatus::Resolved));
    assert!(!IncidentStatus::Resolved.can_transition_to(IncidentStatus::Investigating));
    assert!(!IncidentStatus::Identified.can_transition_to(IncidentStatus::Investigating));
}
