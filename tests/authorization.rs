use app::models::{Incident, Membership, Role, Team, User};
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
async fn owners_can_view_and_update_their_incidents(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let user = member(team.id, Role::Owner).await?;
    let incident = Incident::factory().for_team(team.id).create().await?;

    app.get(format!("/app/api/incidents/{}", incident.id))
        .acting_as(&user)
        .await
        .assert_ok();

    app.post(format!("/app/api/incidents/{}/updates", incident.id))
        .acting_as(&user)
        .json(json!({
            "status": "identified",
            "body": "We found the cause.",
        }))
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn another_teams_incident_is_not_found(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let other_team = Team::factory().create().await?;
    let user = member(team.id, Role::Owner).await?;
    let incident = Incident::factory().for_team(other_team.id).create().await?;

    app.get(format!("/app/api/incidents/{}", incident.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    app.post(format!("/app/api/incidents/{}/updates", incident.id))
        .acting_as(&user)
        .json(json!({
            "status": "identified",
            "body": "Trying to cross the tenant boundary.",
        }))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn viewers_can_view_but_cannot_update(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let user = member(team.id, Role::Viewer).await?;
    let incident = Incident::factory().for_team(team.id).create().await?;

    app.get(format!("/app/api/incidents/{}", incident.id))
        .acting_as(&user)
        .await
        .assert_ok();

    app.post(format!("/app/api/incidents/{}/updates", incident.id))
        .acting_as(&user)
        .json(json!({
            "status": "identified",
            "body": "Viewers should not be able to publish.",
        }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let incident = Incident::factory().for_team(team.id).create().await?;

    app.get(format!("/app/api/incidents/{}", incident.id))
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn a_seeded_user_can_log_in_and_view_an_incident(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let incident = Incident::factory().for_team(team.id).create().await?;
    let user = member(team.id, Role::Owner).await?;

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    login.assert_redirect_to("/app");

    app.get(format!("/app/api/incidents/{}", incident.id))
        .with_cookies_from(&login)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn invalid_credentials_return_to_the_login_form(app: Application) -> laravel::Result<()> {
    app.post("/login")
        .form([("email", "nobody@example.com"), ("password", "wrong")])
        .await
        .assert_redirect()
        .assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn login_attempts_are_rate_limited(app: Application) -> laravel::Result<()> {
    for _ in 0..5 {
        app.post("/login")
            .form([("email", "nobody@example.com"), ("password", "wrong")])
            .await
            .assert_redirect();
    }

    app.post("/login")
        .form([("email", "nobody@example.com"), ("password", "wrong")])
        .await
        .assert_status(429);

    Ok(())
}
