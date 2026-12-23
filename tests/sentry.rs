use app::services::sentry::SentryGuard;
use laravel::testing::prelude::*;

fn app_with_invalid_sentry_dsn() -> Application {
    app::testing::configure().with_env("SENTRY_DSN", "not-a-dsn").create()
}

#[laravel::test]
async fn sentry_is_a_no_op_without_a_dsn(app: Application) {
    let guard = app.resolve::<SentryGuard>().await;
    assert!(!guard.is_enabled());
    assert!(sentry::Hub::current().client().is_none());
}

#[laravel::test(app = app_with_invalid_sentry_dsn)]
async fn an_invalid_dsn_disables_sentry_without_panicking(app: Application) {
    let guard = app.resolve::<SentryGuard>().await;
    assert!(!guard.is_enabled());
    assert!(sentry::Hub::current().client().is_none());
}
