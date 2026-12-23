use ::sentry::ClientInitGuard;
use ::sentry::types::Dsn;

use crate::config::services::Sentry;

pub struct SentryGuard(Option<ClientInitGuard>);

impl SentryGuard {
    pub fn is_enabled(&self) -> bool {
        self.0.is_some()
    }
}

pub fn is_configured(section: &Sentry) -> bool {
    configured_dsn(section).is_some_and(|dsn| dsn.parse::<Dsn>().is_ok())
}

pub fn init(section: &Sentry) -> SentryGuard {
    let Some(raw) = configured_dsn(section) else {
        return SentryGuard(None);
    };

    let dsn = match raw.parse::<Dsn>() {
        Ok(dsn) => dsn,
        Err(error) => {
            tracing::warn!(%error, "invalid SENTRY_DSN; Sentry disabled");
            return SentryGuard(None);
        }
    };

    let traces_sample_rate = if (0.0..=1.0).contains(&section.traces_sample_rate) {
        section.traces_sample_rate
    } else {
        tracing::warn!(
            value = section.traces_sample_rate,
            "SENTRY_TRACES_SAMPLE_RATE must be between 0.0 and 1.0; using 0.0"
        );
        0.0
    };

    let mut options = sentry::ClientOptions::new()
        .maybe_release(sentry::release_name!())
        .traces_sample_rate(traces_sample_rate);
    options.dsn = Some(dsn);

    SentryGuard(Some(sentry::init(options)))
}

fn configured_dsn(section: &Sentry) -> Option<&str> {
    section.dsn.as_deref().map(str::trim).filter(|dsn| !dsn.is_empty())
}
