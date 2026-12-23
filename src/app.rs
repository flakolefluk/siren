use ::sentry as sentry_sdk;
use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};
use sentry_sdk::integrations::tracing::{ErrorLayer, LogLayer, SpanLayer};
use tracing_subscriber::Layer;
use tracing_subscriber::filter::LevelFilter;

use crate::config::services::{Sentry, Sms};
use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::User;
use crate::routes;
use crate::services::embeddings;
use crate::services::sentry::{self, SentryGuard};
use crate::services::sms::SmsSender;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_logging(|logging, config| {
            if sentry::is_configured(config.section::<Sentry>()) {
                logging
                    .layer(SpanLayer::new().with_filter(LevelFilter::DEBUG))
                    .layer(LogLayer::new().with_filter(LevelFilter::INFO))
                    .layer(ErrorLayer::new().with_filter(LevelFilter::ERROR));
            }
        })
        .with_services(|app| {
            app.search()
                .embed_with(|texts: Vec<String>| async move { Ok(embeddings::local_embeddings(texts)) });

            app.singleton(async |app| {
                let section = app.config().section::<Sms>();

                Ok::<SmsSender, laravel::Error>(SmsSender::from_config(section))
            });

            app.singleton(async |app| {
                let section = app.config().section::<Sentry>();

                Ok::<SentryGuard, laravel::Error>(sentry::init(section))
            });
        })
        .booted(|app| async move {
            app.resolve::<SentryGuard>().await?;
            Ok(())
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
