use laravel::prelude::*;

use crate::http::handlers::{status_pages, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/{team}", status_pages::show);

    route.fallback(async || laravel::abort(404));
}
