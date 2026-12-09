use laravel::auth::{Auth, EmailVerification};
use laravel::hash::Password;
use laravel::model::create;
use laravel::prelude::*;
use laravel::str;
use laravel::view::View;

use crate::models::{Membership, Role, Team, User};

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    pub email: String,
    #[validate(required, password, confirmed)]
    pub password: Password,
    #[serde(default)]
    pub team_name: Option<String>,
}

pub async fn show() -> View {
    view("auth.register", data! {})
}

pub async fn store(
    auth: Auth<User>,
    verification: EmailVerification<User>,
    Valid(input): Valid<Register>,
) -> laravel::Result<Redirect> {
    let user = create!(User {
        name: &input.name,
        email: &input.email,
        password: &input.password,
    })
    .await?;

    auth.login(&user).await?;

    let team_name = input
        .team_name
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| format!("{}'s team", user.name));
    let base = team_name.as_str().slug();
    let base = if base.is_empty() { "team".to_owned() } else { base };
    let slug = format!("{}-{}", base, str::random(6).to_lowercase());

    let team = create!(Team { name: team_name, slug }).await?;

    create!(Membership {
        team_id: team.id,
        user_id: user.id,
        role: Role::Owner,
    })
    .await?;

    verification.send_link(&user).await?;

    Ok(Redirect::to("/app").with("status", "Welcome to Siren. Check your inbox to verify your email."))
}
