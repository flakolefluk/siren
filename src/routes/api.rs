use laravel::auth::Authenticate;
use laravel::prelude::*;
use serde_json::json;

use crate::http::guards::ApiTokens;
use crate::http::handlers::{api_incidents, api_services, incident_updates, incidents};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.middleware(Authenticate::via::<ApiTokens>()).group(|route| {
        route.get("/incidents", api_incidents::index);
        route.post("/incidents", api_incidents::store);
        route.get("/incidents/{incident}", incidents::show);
        route.post("/incidents/{incident}/updates", incident_updates::store);
        route.get("/services", api_services::index);
    });
}
