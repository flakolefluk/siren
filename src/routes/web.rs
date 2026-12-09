use laravel::http::middleware::ValidateSignature;
use laravel::prelude::*;

use crate::http::handlers::{
    auth, console_incident_updates, console_incidents, incident_updates, incidents, status_pages, subscriptions,
    welcome,
};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.get("/login", auth::show);
    route.post("/login", auth::login);
    route.post("/logout", auth::logout);

    route.get("/app", console_incidents::index);
    route.get("/app/incidents", console_incidents::index);
    route.get("/app/incidents/create", console_incidents::create);
    route.post("/app/incidents", console_incidents::store);
    route.get("/app/incidents/{incident}", console_incidents::show);
    route.post("/app/incidents/{incident}/updates", console_incident_updates::store);

    route.get("/app/api/incidents/{incident}", incidents::show);
    route.post("/app/api/incidents/{incident}/updates", incident_updates::store);

    route.post("/{team}/subscribe", subscriptions::store);
    route
        .get("/subscribe/verify/{subscription}", subscriptions::verify)
        .middleware(ValidateSignature);
    route
        .get("/subscribe/unsubscribe/{subscription}", subscriptions::unsubscribe)
        .middleware(ValidateSignature);

    route.get("/{team}/feed", status_pages::feed);
    route.get("/{team}/incidents/{incident}", status_pages::incident);
    route.get("/{team}", status_pages::show);

    route.fallback(async || laravel::abort(404));
}
