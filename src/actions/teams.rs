use laravel::model::create;
use laravel::prelude::*;
use laravel::str;

use crate::models::{Membership, Role, Team, User};

pub async fn create_for_user(user: &User, team_name: Option<String>) -> laravel::Result<Team> {
    let name = team_name
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| format!("{}'s team", user.name));

    let base = name.as_str().slug();
    let base = if base.is_empty() { "team".to_owned() } else { base };
    let slug = format!("{}-{}", base, str::random(6).to_lowercase());

    let team = create!(Team { name, slug }).await?;

    create!(Membership {
        team_id: team.id,
        user_id: user.id,
        role: Role::Owner,
    })
    .await?;

    Ok(team)
}
