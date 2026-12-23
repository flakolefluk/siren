use app::actions;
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
async fn the_default_team_status_page_is_served_at_the_root(app: Application) -> laravel::Result<()> {
    let team = Team::factory()
        .state(|team, _| team.name("Root Status"))
        .create()
        .await?;

    Service::factory()
        .for_team(team.id)
        .state(|service, _| service.name("Public API"))
        .create()
        .await?;

    let incident = Incident::factory()
        .for_team(team.id)
        .state(|incident, _| incident.title("Elevated database latency"))
        .create()
        .await?;

    let response = app.get("/").await;
    response
        .assert_ok()
        .assert_see("Root Status")
        .assert_see("Public API")
        .assert_see("Elevated database latency")
        .assert_see("href=\"/feed\"")
        .assert_see(&format!("href=\"/incidents/{}\"", incident.id));

    let etag = response
        .header("etag")
        .expect("the root status page has an ETag")
        .to_owned();
    app.get("/").header("if-none-match", &etag).await.assert_status(304);

    app.get("/feed")
        .await
        .assert_ok()
        .assert_see("Elevated database latency");

    app.get("/events?once=1")
        .await
        .assert_ok()
        .assert_see("update")
        .assert_see("version");

    app.get("/status-version")
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_header_contains("content-type", "application/json")
        .assert_see("version");

    app.get(format!("/incidents/{}", incident.id))
        .await
        .assert_ok()
        .assert_see("Elevated database latency")
        .assert_see("href=\"/\"");

    Ok(())
}

#[laravel::test]
async fn explicit_team_paths_remain_available_beside_the_root(app: Application) -> laravel::Result<()> {
    let first = Team::factory()
        .state(|team, _| team.name("First Team"))
        .create()
        .await?;
    let second = Team::factory()
        .state(|team, _| team.name("Second Team"))
        .create()
        .await?;

    app.get("/")
        .await
        .assert_ok()
        .assert_see("First Team")
        .assert_dont_see("Second Team");
    app.get(format!("/{}", first.slug))
        .await
        .assert_ok()
        .assert_see("First Team");
    app.get(format!("/{}", second.slug))
        .await
        .assert_ok()
        .assert_see("Second Team");

    Ok(())
}

#[laravel::test]
async fn the_public_page_has_an_sse_fallback(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;

    let page = app.get(format!("/{}", team.slug)).await;
    page.assert_ok()
        .assert_see(&format!("data-status-version=\"{}\"", team.id))
        .assert_see(&format!("data-status-version-url=\"/{}/status-version\"", team.slug))
        .assert_see("new EventSource(")
        .assert_see("pollStatusVersion")
        .assert_see("function reloadPage")
        .assert_see("if (polling || reloading)")
        .assert_see("pagehide");
    let events = app.get(format!("/{}/events?once=1", team.slug)).await;
    events.assert_ok().assert_see("update").assert_see("version");
    assert!(
        events.text().contains(&format!("\"version\":\"{}\"", team.id)),
        "the stream should start with the page's current version"
    );

    Ok(())
}

#[laravel::test]
async fn the_status_version_endpoint_matches_the_page_and_changes_after_a_publish(
    app: Application,
) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let incident = Incident::factory().for_team(team.id).create().await?;

    let page = app.get(format!("/{}", team.slug)).await;
    page.assert_ok();

    let response = app.get(format!("/{}/status-version", team.slug)).await;
    response
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_header_contains("content-type", "application/json");
    let before = response.json()["version"]
        .as_str()
        .expect("the status version payload has a string version")
        .to_owned();
    assert!(
        page.text().contains(&format!("data-status-version=\"{before}\"")),
        "the page should embed the same version the poll endpoint returns"
    );

    app.travel(1.minutes());
    actions::incidents::publish_update(incident, IncidentStatus::Identified, "We found the cause.".to_owned()).await?;

    let response = app.get(format!("/{}/status-version", team.slug)).await;
    response.assert_ok();
    let after = response.json()["version"]
        .as_str()
        .expect("the status version payload has a string version")
        .to_owned();
    assert_ne!(before, after, "an incident update should change the polled version");

    Ok(())
}

#[laravel::test]
async fn the_sse_stream_reports_a_new_version_after_an_incident_update(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let incident = Incident::factory().for_team(team.id).create().await?;

    let before = app.get(format!("/{}/events?once=1", team.slug)).await;
    before.assert_ok();
    let before = before.text();

    app.travel(1.minutes());
    actions::incidents::publish_update(incident, IncidentStatus::Identified, "We found the cause.".to_owned()).await?;

    let after = app.get(format!("/{}/events?once=1", team.slug)).await;
    after.assert_ok();
    let after = after.text();
    assert_ne!(before, after, "an incident update should change the SSE version");

    Ok(())
}

#[laravel::test]
async fn an_unknown_team_returns_not_found(app: Application) {
    app.get("/does-not-exist").await.assert_not_found();
    app.get("/does-not-exist/status-version").await.assert_not_found();
}

#[laravel::test]
fn incident_status_transitions_are_explicit() {
    assert!(IncidentStatus::Investigating.can_transition_to(IncidentStatus::Identified));
    assert!(IncidentStatus::Monitoring.can_transition_to(IncidentStatus::Resolved));
    assert!(!IncidentStatus::Resolved.can_transition_to(IncidentStatus::Investigating));
    assert!(!IncidentStatus::Identified.can_transition_to(IncidentStatus::Investigating));
}
