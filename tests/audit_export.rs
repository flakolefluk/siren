use app::actions;
use app::models::{Impact, Membership, Role, Team, User};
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
async fn owners_can_export_the_audit_log(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let user = member(team.id, Role::Owner).await?;

    actions::incidents::declare(&team, "Audited incident", Impact::Major).await?;

    app.get("/app/audit.csv")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("incident.declared");

    Ok(())
}

#[laravel::test]
async fn viewers_cannot_export_the_audit_log(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let user = member(team.id, Role::Viewer).await?;

    app.get("/app/audit.csv").acting_as(&user).await.assert_forbidden();

    Ok(())
}
