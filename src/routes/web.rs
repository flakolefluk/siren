use laravel::prelude::*;

use crate::http::handlers::{auth, incident_updates, incidents, status_pages, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.get("/login", auth::show);
    route.post("/login", auth::login);
    route.post("/logout", auth::logout);

    route.get("/app/incidents/{incident}", incidents::show);
    route.post("/app/incidents/{incident}/updates", incident_updates::store);

    route.get("/{team}/feed", status_pages::feed);
    route.get("/{team}/incidents/{incident}", status_pages::incident);
    route.get("/{team}", status_pages::show);

    route.fallback(async || laravel::abort(404));
}
