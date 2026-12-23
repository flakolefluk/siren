use ::sentry as sentry_sdk;
use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};
use sentry_sdk::integrations::tracing::{ErrorLayer, LogLayer, SpanLayer};
use tracing_subscriber::Layer;
use tracing_subscriber::filter::LevelFilter;

use crate::config::services::{Embeddings, ReverbClient, Sentry, Sms};
use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::User;
use crate::routes;
use crate::services::embeddings::{self, Embedder};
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
        .with_views(|views, config| {
            let reverb = config.section::<ReverbClient>();

            views.share(
                "reverb",
                serde_json::json!({
                    "key": reverb.key.clone().unwrap_or_default(),
                    "wsHost": reverb.host,
                    "wsPort": reverb.port,
                    "wssPort": reverb.port,
                    "forceTLS": reverb.scheme == "https",
                }),
            );
        })
        .with_services(|app| {
            app.mail().extend("resend", async |_app, definition| {
                let laravel::config::mail::MailerConfig::Resend(settings) = definition.config() else {
                    return Err(laravel::Error::msg(
                        "the resend driver requires the resend mailer configuration",
                    ));
                };

                Ok(crate::services::resend::ResendTransport::new(settings.clone()))
            });

            app.singleton_as(async |app| {
                let section = app.config().section::<Embeddings>();

                embeddings::from_config(section)
            });

            app.search().embed_with(|texts: Vec<String>| async move {
                let embedder = laravel::resolve::<dyn Embedder>().await?;

                embedder.embed(texts).await
            });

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
            app.resolve::<dyn Embedder>().await?;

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
