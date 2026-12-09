use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde::Serialize;

use super::console::current_team;
use crate::actions::audit;
use crate::models::{Membership, Role, TeamPolicy, User};

#[derive(Serialize)]
pub struct SettingsMember {
    pub membership_id: i64,
    pub user_id: i64,
    pub name: String,
    pub email: String,
    pub role: Role,
}

#[laravel::input]
#[validate(authenticated)]
pub struct TeamSettings {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, max_length(7))]
    pub accent_color: String,
    #[serde(default)]
    pub logo_url: Option<String>,
    #[serde(default)]
    pub support_url: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewMember {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    pub role: Role,
}

#[laravel::input]
#[validate(authenticated)]
pub struct MemberRole {
    pub role: Role,
}

pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    let (team, membership) = current_team(&user).await?;

    let memberships = Membership::query()
        .filter(Membership::team_id.eq(team.id))
        .order_by(Membership::id.asc())
        .get()
        .await?;

    let mut members = Vec::with_capacity(memberships.len());

    for membership in memberships {
        let member = User::find_or_fail(membership.user_id).await?;

        members.push(SettingsMember {
            membership_id: membership.id,
            user_id: member.id,
            name: member.name,
            email: member.email,
            role: membership.role,
        });
    }

    Ok(inertia::render(
        "Settings/Show",
        props! {
            team,
            members,
            can_manage => membership.role.can_manage_team(),
        },
    ))
}

pub async fn update_team(user: Authenticated<User>, Valid(input): Valid<TeamSettings>) -> laravel::Result<Redirect> {
    let (mut team, _membership) = current_team(&user).await?;
    user.authorize(TeamPolicy::update, &team).await?;

    let logo_url = clean_url(input.logo_url);
    let support_url = clean_url(input.support_url);

    update!(team {
        name: input.name,
        accent_color: input.accent_color,
        logo_url,
        support_url,
    })
    .await?;

    audit::record(
        team.id,
        Some(user.id),
        "team.updated",
        "team",
        team.id,
        Some(serde_json::json!({ "name": team.name })),
    )
    .await?;

    Ok(Redirect::to("/app/settings"))
}

pub async fn store_member(user: Authenticated<User>, Valid(input): Valid<NewMember>) -> laravel::Result<Redirect> {
    let (team, _membership) = current_team(&user).await?;
    user.authorize(TeamPolicy::update, &team).await?;

    let Some(member) = User::query()
        .filter(User::email.eq(input.email.as_str()))
        .first()
        .await?
    else {
        return Ok(Redirect::to("/app/settings").with("status", "No account uses that email yet."));
    };

    let exists = Membership::query()
        .filter(Membership::team_id.eq(team.id))
        .filter(Membership::user_id.eq(member.id))
        .exists()
        .await?;

    if exists {
        return Ok(Redirect::to("/app/settings").with("status", "That person is already a member."));
    }

    let membership = create!(Membership {
        team_id: team.id,
        user_id: member.id,
        role: input.role,
    })
    .await?;

    audit::record(
        team.id,
        Some(user.id),
        "membership.created",
        "membership",
        membership.id,
        Some(serde_json::json!({ "user_id": member.id, "role": input.role })),
    )
    .await?;

    Ok(Redirect::to("/app/settings"))
}

pub async fn update_member(
    user: Authenticated<User>,
    membership: Membership,
    Valid(input): Valid<MemberRole>,
) -> laravel::Result<Redirect> {
    let (team, _membership) = current_team(&user).await?;
    user.authorize(TeamPolicy::update, &team).await?;

    if membership.team_id != team.id {
        return Ok(Redirect::to("/app/settings"));
    }

    if membership.role == Role::Owner && input.role != Role::Owner && owner_count(team.id).await? == 1 {
        return Ok(Redirect::to("/app/settings").with("status", "Keep at least one owner."));
    }

    let role = input.role;
    let mut membership = membership;

    update!(membership { role }).await?;

    audit::record(
        team.id,
        Some(user.id),
        "membership.role_changed",
        "membership",
        membership.id,
        Some(serde_json::json!({ "user_id": membership.user_id, "role": role })),
    )
    .await?;

    Ok(Redirect::to("/app/settings"))
}

pub async fn destroy_member(user: Authenticated<User>, membership: Membership) -> laravel::Result<Redirect> {
    let (team, _membership) = current_team(&user).await?;
    user.authorize(TeamPolicy::update, &team).await?;

    if membership.team_id != team.id {
        return Ok(Redirect::to("/app/settings"));
    }

    if membership.role == Role::Owner && owner_count(team.id).await? == 1 {
        return Ok(Redirect::to("/app/settings").with("status", "Keep at least one owner."));
    }

    Membership::query()
        .filter(Membership::id.eq(membership.id))
        .delete()
        .await?;

    audit::record(
        team.id,
        Some(user.id),
        "membership.removed",
        "membership",
        membership.id,
        Some(serde_json::json!({ "user_id": membership.user_id })),
    )
    .await?;

    Ok(Redirect::to("/app/settings"))
}

async fn owner_count(team_id: i64) -> laravel::Result<u64> {
    Membership::query()
        .filter(Membership::team_id.eq(team_id))
        .filter(Membership::role.eq(Role::Owner))
        .count()
        .await
}

fn clean_url(value: Option<String>) -> Option<String> {
    value.filter(|value| !value.trim().is_empty())
}
