use app::actions;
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
async fn a_bearer_token_can_read_a_team_incident(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let user = member(team.id, Role::Responder).await?;
    let incident = Incident::factory().for_team(team.id).create().await?;
    let token = actions::tokens::issue(user).await?;

    app.get(format!("/api/incidents/{}", incident.id))
        .token(&token)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_missing_or_bad_token_is_unauthorized(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let incident = Incident::factory().for_team(team.id).create().await?;
    let path = format!("/api/incidents/{}", incident.id);

    app.get(&path).await.assert_unauthorized();
    app.get(&path).token("not-a-real-token").await.assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn a_token_cannot_read_another_teams_incident(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let other_team = Team::factory().create().await?;
    let user = member(team.id, Role::Owner).await?;
    let incident = Incident::factory().for_team(other_team.id).create().await?;
    let token = actions::tokens::issue(user).await?;

    app.get(format!("/api/incidents/{}", incident.id))
        .token(&token)
        .await
        .assert_not_found();

    Ok(())
}
