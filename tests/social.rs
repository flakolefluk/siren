use app::models::User;
use laravel::auth::social::{self, Provider};
use laravel::testing::prelude::*;

#[laravel::test]
async fn people_can_sign_in_with_github(app: Application) -> laravel::Result<()> {
    let social = social::fake().with(
        Provider::GITHUB,
        social::User::fake("gh-123")
            .name("Taylor Otwell")
            .verified_email("taylor@example.com"),
    );

    app.get("/auth/github/redirect").await.assert_redirect();
    social.assert_redirected(Provider::GITHUB);

    let response = app.get("/auth/github/callback").await;
    response.assert_redirect_to("/app");

    app.get("/app").with_cookies_from(&response).await.assert_ok();

    app.assert_database_has(
        "users",
        json!({
            "email": "taylor@example.com",
            "provider": "github",
            "provider_id": "gh-123",
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn social_login_links_an_existing_account_by_email(app: Application) -> laravel::Result<()> {
    let existing = User::factory()
        .state(|user, _| user.email("linked@example.com"))
        .create()
        .await?;

    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123")
            .name("Existing Person")
            .verified_email("linked@example.com"),
    );

    app.get("/auth/google/callback").await.assert_redirect_to("/app");

    let user = User::find_or_fail(existing.id).await?;
    assert_eq!(user.provider.as_deref(), Some("google"));
    assert_eq!(user.provider_id.as_deref(), Some("google-123"));

    let count = User::query()
        .filter(User::email.eq("linked@example.com"))
        .count()
        .await?;
    assert_eq!(count, 1);

    Ok(())
}

#[laravel::test]
async fn unverified_provider_emails_are_rejected(app: Application) -> laravel::Result<()> {
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-456")
            .name("Unverified")
            .unverified_email("unverified@example.com"),
    );

    app.get("/auth/google/callback").await.assert_redirect_to("/login");

    let count = User::query()
        .filter(User::email.eq("unverified@example.com"))
        .count()
        .await?;
    assert_eq!(count, 0);

    Ok(())
}
