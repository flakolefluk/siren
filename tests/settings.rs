use app::models::{Membership, Role, Team, User};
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

async fn membership_of(user: &User, team: &Team) -> laravel::Result<Membership> {
    Membership::query()
        .filter(Membership::user_id.eq(user.id))
        .filter(Membership::team_id.eq(team.id))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("membership missing"))
}

#[laravel::test]
async fn owners_can_update_team_branding(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let user = member(team.id, Role::Owner).await?;

    app.post("/app/settings/team")
        .acting_as(&user)
        .form([
            ("name", "Acme Status"),
            ("accent_color", "#0f766e"),
            ("logo_url", "https://example.com/logo.png"),
            ("support_url", "https://example.com/help"),
        ])
        .await
        .assert_redirect_to("/app/settings");

    let team = Team::find_or_fail(team.id).await?;
    assert_eq!(team.name, "Acme Status");
    assert_eq!(team.accent_color, "#0f766e");

    app.get(format!("/{}", team.slug))
        .await
        .assert_ok()
        .assert_see("#0f766e")
        .assert_see("https://example.com/help");

    Ok(())
}

#[laravel::test]
async fn viewers_cannot_update_team_branding(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let user = member(team.id, Role::Viewer).await?;

    app.post("/app/settings/team")
        .acting_as(&user)
        .form([("name", "Hijacked"), ("accent_color", "#000000")])
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn owners_can_add_and_change_members(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let owner = member(team.id, Role::Owner).await?;

    let invitee = User::factory()
        .state(|user, _| user.email("invitee@example.com"))
        .create()
        .await?;

    app.post("/app/settings/members")
        .acting_as(&owner)
        .form([("email", "invitee@example.com"), ("role", "responder")])
        .await
        .assert_redirect_to("/app/settings");

    let membership = membership_of(&invitee, &team).await?;
    assert_eq!(membership.role, Role::Responder);

    app.patch(format!("/app/settings/members/{}", membership.id))
        .acting_as(&owner)
        .form([("role", "admin")])
        .await
        .assert_redirect_to("/app/settings");

    let membership = Membership::find_or_fail(membership.id).await?;
    assert_eq!(membership.role, Role::Admin);

    Ok(())
}

#[laravel::test]
async fn the_last_owner_cannot_be_demoted_or_removed(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let owner = member(team.id, Role::Owner).await?;
    let membership = membership_of(&owner, &team).await?;

    app.patch(format!("/app/settings/members/{}", membership.id))
        .acting_as(&owner)
        .form([("role", "viewer")])
        .await
        .assert_redirect_to("/app/settings");

    let membership = Membership::find_or_fail(membership.id).await?;
    assert_eq!(membership.role, Role::Owner);

    app.delete(format!("/app/settings/members/{}", membership.id))
        .acting_as(&owner)
        .await
        .assert_redirect_to("/app/settings");

    assert!(Membership::find(membership.id).await?.is_some());

    Ok(())
}
