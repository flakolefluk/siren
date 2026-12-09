use app::models::{Membership, Role, Team, User};
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_can_register_and_get_a_team(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    app.post("/register")
        .form([
            ("name", "Taylor Otwell"),
            ("email", "taylor@example.com"),
            ("password", "secret-password"),
            ("password_confirmation", "secret-password"),
            ("team_name", "Laravel Cloud"),
        ])
        .await
        .assert_redirect_to("/app");

    let user = User::query()
        .filter(User::email.eq("taylor@example.com"))
        .first()
        .await?
        .expect("the user was created");

    assert!(user.email_verified_at.is_none());

    let team = Team::query()
        .filter(Team::name.eq("Laravel Cloud"))
        .first()
        .await?
        .expect("the team was created");

    let membership = Membership::query()
        .filter(Membership::team_id.eq(team.id))
        .filter(Membership::user_id.eq(user.id))
        .first()
        .await?
        .expect("the user owns the team");

    assert_eq!(membership.role, Role::Owner);
    assert!(team.slug.starts_with("laravel-cloud-"));

    mail.assert_queued::<VerificationEmail>();

    Ok(())
}

#[laravel::test]
async fn registration_requires_a_unique_email(app: Application) -> laravel::Result<()> {
    User::factory()
        .state(|user, _| user.email("taken@example.com"))
        .create()
        .await?;

    app.post("/register")
        .from("/register")
        .form([
            ("name", "Someone"),
            ("email", "taken@example.com"),
            ("password", "secret-password"),
            ("password_confirmation", "secret-password"),
        ])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    Ok(())
}

#[laravel::test]
async fn the_registration_page_renders(app: Application) {
    app.get("/register").await.assert_ok().assert_see("Create your account");
}
