use laravel::errors::Status;

use crate::models::{Membership, Team, User};

#[derive(Debug, thiserror::Error, Status)]
#[error("You do not belong to a team yet.")]
#[status(404)]
pub struct NoTeam;

pub async fn current_team(user: &User) -> laravel::Result<(Team, Membership)> {
    let membership = Membership::query()
        .filter(Membership::user_id.eq(user.id))
        .order_by(Membership::id.asc())
        .first()
        .await?
        .ok_or(NoTeam)?;

    let team = Team::query()
        .filter(Team::id.eq(membership.team_id))
        .first()
        .await?
        .ok_or(NoTeam)?;

    laravel::context::add("team_id", team.id);

    Ok((team, membership))
}
