use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::{Throttle, ValidateSignature};
use laravel::prelude::*;

use crate::http::handlers::{
    audit_exports, auth, console_incident_updates, console_incidents, console_search, console_services,
    console_settings, email_verification, incident_services, incident_updates, incidents, passwords,
    postmortem_attachments, postmortems, registration, social, status_pages, subscriptions,
};

pub fn routes(route: &mut Router) {
    route.get("/", status_pages::home);

    route.get("/login", auth::show);
    route.post("/login", auth::login);
    route.post("/logout", auth::logout);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", registration::show);
        route.post("/register", registration::store);
        route.get("/auth/{provider}/redirect", social::redirect);
        route.get("/auth/{provider}/callback", social::callback);
        route.get("/forgot-password", passwords::show_forgot_password);
        route.post("/forgot-password", passwords::send_reset_link);
        route.get("/reset-password/{token}", passwords::show_reset_password);
        route.post("/reset-password", passwords::reset_password);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/verify-email", email_verification::notice);
        route
            .post("/verify-email", email_verification::resend)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));
        route
            .get("/verify-email/{id}/{hash}", email_verification::verify)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));
    });

    route.get("/app", console_incidents::index);
    route.get("/app/incidents", console_incidents::index);
    route.get("/app/audit.csv", audit_exports::export);
    route.get("/app/search", console_search::index);

    route.get("/app/services", console_services::index);
    route.get("/app/services/create", console_services::create);
    route.post("/app/services", console_services::store);
    route.get("/app/services/{service}/edit", console_services::edit);
    route.patch("/app/services/{service}", console_services::update);
    route.delete("/app/services/{service}", console_services::destroy);

    route.get("/app/settings", console_settings::show);
    route.post("/app/settings/team", console_settings::update_team);
    route.post("/app/settings/members", console_settings::store_member);
    route.patch("/app/settings/members/{membership}", console_settings::update_member);
    route.delete("/app/settings/members/{membership}", console_settings::destroy_member);
    route.get("/app/incidents/create", console_incidents::create);
    route.post("/app/incidents", console_incidents::store);
    route.get("/app/incidents/{incident}", console_incidents::show);
    route.post("/app/incidents/{incident}/updates", console_incident_updates::store);
    route.post("/app/incidents/{incident}/services", incident_services::store);
    route.delete(
        "/app/incidents/{incident}/services/{service}",
        incident_services::destroy,
    );
    route.post("/app/incidents/{incident}/postmortem", postmortems::store);
    route.post("/app/incidents/{incident}/postmortem/publish", postmortems::publish);
    route.post(
        "/app/incidents/{incident}/postmortem/attachments",
        postmortem_attachments::store,
    );
    route.get("/app/attachments/{postmortem_attachment}", postmortem_attachments::show);
    route.delete(
        "/app/attachments/{postmortem_attachment}",
        postmortem_attachments::destroy,
    );

    route.get("/app/api/incidents/{incident}", incidents::show);
    route.post("/app/api/incidents/{incident}/updates", incident_updates::store);

    route.post("/subscribe", subscriptions::store_home);
    route.post("/subscribe/sms", subscriptions::store_sms_home);
    route
        .get("/subscribe/verify/{subscription}", subscriptions::verify)
        .middleware(ValidateSignature);
    route
        .get("/subscribe/unsubscribe/{subscription}", subscriptions::unsubscribe)
        .middleware(ValidateSignature);

    route.get("/feed", status_pages::home_feed);
    route.get("/events", status_pages::home_events);
    route.get("/status-version", status_pages::home_version);
    route.get("/incidents/{incident}", status_pages::home_incident);

    // Explicit team-scoped status pages remain available for multi-team setups.
    route.post("/{team}/subscribe", subscriptions::store);
    route.post("/{team}/subscribe/sms", subscriptions::store_sms);
    route.get("/{team}/feed", status_pages::feed);
    route.get("/{team}/events", status_pages::events);
    route.get("/{team}/status-version", status_pages::version);
    route.get("/{team}/incidents/{incident}", status_pages::incident);
    route.get("/{team}", status_pages::show);

    route.fallback(async || laravel::abort(404));
}
