use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::console::current_team;
use crate::models::{Incident, User};

#[laravel::query]
pub struct SearchQuery {
    #[default]
    pub q: String,
}

pub async fn index(user: Authenticated<User>, Query(query): Query<SearchQuery>) -> laravel::Result<Page> {
    let (team, membership) = current_team(&user).await?;
    let terms = query.q.trim().to_owned();

    let results = if terms.is_empty() {
        Vec::new()
    } else {
        Incident::search(terms.as_str())
            .filter(Incident::team_id.eq(team.id))
            .limit(50)
            .get()
            .await?
    };

    Ok(inertia::render(
        "Search/Index",
        props! {
            team,
            query => terms,
            results,
            can_update => membership.role.can_update_incidents(),
        },
    ))
}
