use laravel::model::update;
use laravel::str;
use sha2::{Digest, Sha256};

use crate::models::User;

pub async fn issue(mut user: User) -> laravel::Result<String> {
    let token = str::random(48);
    let hash = hex::encode(Sha256::digest(token.as_bytes()));

    update!(user { api_token: Some(hash) }).await?;

    Ok(token)
}
