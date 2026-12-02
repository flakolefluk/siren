use laravel::broadcast::Channels;
use laravel::prelude::*;

use crate::models::{Membership, User};

pub fn routes(channel: &mut Channels) {
    channel.private("example-channel", async || true);
    channel.private("team.{team}.incidents", team_incidents);
}

async fn team_incidents(Params(team): Params<i64>, user: Authenticated<User>) -> laravel::Result<bool> {
    Ok(Membership::role_for(user.id, team).await?.is_some())
}
