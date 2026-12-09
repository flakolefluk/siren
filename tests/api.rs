use app::actions;
use app::models::{Incident, IncidentStatus, Membership, Role, Service, Team, User};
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
async fn the_api_reports_laravels_version(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION }));
}

#[laravel::test]
async fn the_api_requires_a_token(app: Application) {
    app.get("/api/incidents").await.assert_unauthorized();
}

#[laravel::test]
async fn the_api_lists_team_incidents(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let user = member(team.id, Role::Owner).await?;
    let token = actions::tokens::issue(user.clone()).await?;

    Incident::factory()
        .for_team(team.id)
        .state(|incident, _| incident.title("API incident"))
        .create()
        .await?;

    app.get("/api/incidents")
        .header("authorization", format!("Bearer {token}"))
        .await
        .assert_ok()
        .assert_json(json!([{ "title": "API incident" }]));

    Ok(())
}

#[laravel::test]
async fn the_api_can_declare_and_update_an_incident(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let user = member(team.id, Role::Responder).await?;
    let token = actions::tokens::issue(user.clone()).await?;

    app.post("/api/incidents")
        .header("authorization", format!("Bearer {token}"))
        .json(json!({
            "title": "Declared through the API",
            "impact": "major",
            "summary": "Investigating now.",
        }))
        .await
        .assert_ok()
        .assert_json(json!({ "title": "Declared through the API", "impact": "major" }));

    let incident = Incident::query()
        .filter(Incident::title.eq("Declared through the API"))
        .first()
        .await?
        .expect("the incident was created");

    assert_eq!(incident.summary, "Investigating now.");

    app.post(format!("/api/incidents/{}/updates", incident.id))
        .header("authorization", format!("Bearer {token}"))
        .json(json!({ "status": "identified", "body": "Cause found." }))
        .await
        .assert_ok()
        .assert_json(json!({ "status": "identified" }));

    let incident = Incident::find_or_fail(incident.id).await?;
    assert_eq!(incident.status, IncidentStatus::Identified);

    Ok(())
}

#[laravel::test]
async fn the_api_lists_team_services(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let user = member(team.id, Role::Viewer).await?;
    let token = actions::tokens::issue(user.clone()).await?;

    Service::factory()
        .for_team(team.id)
        .state(|service, _| service.name("API service"))
        .create()
        .await?;

    app.get("/api/services")
        .header("authorization", format!("Bearer {token}"))
        .await
        .assert_ok()
        .assert_json(json!([{ "name": "API service" }]));

    Ok(())
}
