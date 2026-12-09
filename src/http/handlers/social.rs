use laravel::auth::Auth;
use laravel::auth::social::{self, Provider};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str;

use crate::actions;
use crate::models::{Membership, User};

pub async fn redirect(Params(provider): Params<Provider>) -> laravel::Result<Redirect> {
    social::redirect(provider)
}

pub async fn callback(Params(provider): Params<Provider>, auth: Auth<User>) -> laravel::Result<Redirect> {
    let profile = match social::user(provider).await {
        Ok(profile) => profile,
        Err(social::Error::Denied) => {
            return Ok(Redirect::to("/login").with("status", "Sign in was cancelled."));
        }
        Err(error) => return Err(error.into()),
    };

    let Some(user) = find_or_create(&profile).await? else {
        return Ok(Redirect::to("/login").with("status", "We couldn't confirm your email address with that provider."));
    };

    auth.login(&user).remember(true).await?;

    let has_team = Membership::query()
        .filter(Membership::user_id.eq(user.id))
        .exists()
        .await?;

    if !has_team {
        actions::teams::create_for_user(&user, None).await?;
    }

    Ok(Redirect::to("/app"))
}

async fn find_or_create(profile: &social::User) -> laravel::Result<Option<User>> {
    let linked = User::query()
        .filter(User::provider.eq(profile.provider.as_str()))
        .filter(User::provider_id.eq(profile.id.as_str()))
        .first()
        .await?;

    if linked.is_some() {
        return Ok(linked);
    }

    let Some(email) = profile.verified_email() else {
        return Ok(None);
    };

    if let Some(mut user) = User::query().filter(User::email.eq(email)).first().await? {
        if user.provider.is_none() {
            update!(user {
                provider: Some(profile.provider.as_str().to_owned()),
                provider_id: Some(profile.id.clone()),
            })
            .await?;
        }

        return Ok(Some(user));
    }

    let password = str::password(32);

    let user = create!(User {
        name: profile.name.as_deref().unwrap_or(email),
        email,
        password: &password,
        email_verified_at: Some(laravel::now()),
        provider: Some(profile.provider.as_str().to_owned()),
        provider_id: Some(profile.id.clone()),
    })
    .await?;

    Ok(Some(user))
}
