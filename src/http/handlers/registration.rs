use laravel::auth::{Auth, EmailVerification};
use laravel::hash::Password;
use laravel::model::create;
use laravel::prelude::*;
use laravel::view::View;

use crate::actions;
use crate::models::User;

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

    actions::teams::create_for_user(&user, input.team_name).await?;

    verification.send_link(&user).await?;

    Ok(Redirect::to("/app").with("status", "Welcome to Siren. Check your inbox to verify your email."))
}
