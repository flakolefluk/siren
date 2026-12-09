use app::models::{Membership, Role, Team, User};
use laravel::testing::prelude::*;

fn app_with_reverb() -> Application {
    app::testing::configure()
        .with_env("BROADCAST_CONNECTION", "reverb")
        .with_env("REVERB_APP_ID", "siren")
        .with_env("REVERB_APP_KEY", "siren-key")
        .with_env("REVERB_APP_SECRET", "siren-secret")
        .create()
}

#[laravel::test(app = app_with_reverb)]
async fn team_members_can_subscribe_to_their_incident_channel(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let user = User::factory().create().await?;

    Membership::factory()
        .for_team(team.id)
        .for_user(user.id)
        .state(|membership, _| membership.role(Role::Responder))
        .create()
        .await?;

    let channel = format!("private-team.{}.incidents", team.id);
    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    login.assert_redirect_to("/app");
    let csrf = login.cookie("XSRF-TOKEN").expect("csrf cookie").to_owned();

    app.post("/broadcasting/auth")
        .with_cookies_from(&login)
        .header("x-csrf-token", &csrf)
        .header("x-xsrf-token", &csrf)
        .header("sec-fetch-site", "same-origin")
        .form([
            ("_token", csrf.as_str()),
            ("socket_id", "123.456"),
            ("channel_name", channel.as_str()),
        ])
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test(app = app_with_reverb)]
async fn another_teams_channel_is_forbidden(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let other_team = Team::factory().create().await?;
    let user = User::factory().create().await?;

    Membership::factory()
        .for_team(team.id)
        .for_user(user.id)
        .create()
        .await?;

    let channel = format!("private-team.{}.incidents", other_team.id);
    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    login.assert_redirect_to("/app");
    let csrf = login.cookie("XSRF-TOKEN").expect("csrf cookie").to_owned();

    app.post("/broadcasting/auth")
        .with_cookies_from(&login)
        .header("x-csrf-token", &csrf)
        .header("x-xsrf-token", &csrf)
        .header("sec-fetch-site", "same-origin")
        .form([
            ("_token", csrf.as_str()),
            ("socket_id", "123.456"),
            ("channel_name", channel.as_str()),
        ])
        .await
        .assert_forbidden();

    Ok(())
}
