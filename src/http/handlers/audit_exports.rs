use laravel::errors::Status;
use laravel::http::Download;
use laravel::prelude::*;

use crate::models::{AuditEvent, Membership, User};

#[derive(Debug, thiserror::Error, Status)]
#[error("You do not belong to a team yet.")]
#[status(404)]
pub struct NoTeam;

#[derive(Debug, thiserror::Error, Status)]
#[error("Only owners and admins can export the audit log.")]
#[status(403)]
pub struct Forbidden;

pub async fn export(user: Authenticated<User>) -> laravel::Result<Download> {
    let membership = Membership::query()
        .filter(Membership::user_id.eq(user.id))
        .order_by(Membership::id.asc())
        .first()
        .await?
        .ok_or(NoTeam)?;

    if !membership.role.can_manage_team() {
        return Err(Forbidden.into());
    }

    let events = AuditEvent::query()
        .filter(AuditEvent::team_id.eq(membership.team_id))
        .order_by(AuditEvent::created_at.desc())
        .limit(10_000)
        .get()
        .await?;

    let mut csv = String::from("id,action,subject_type,subject_id,actor_id,created_at,metadata\n");

    for event in events {
        csv.push_str(&format!(
            "{},{},{},{},{},{},{}\n",
            event.id,
            field(&event.action),
            field(&event.subject_type),
            event.subject_id,
            event.actor_id.map(|actor_id| actor_id.to_string()).unwrap_or_default(),
            event.created_at,
            event.metadata.as_deref().map(field).unwrap_or_default(),
        ));
    }

    Ok(Download::new("audit-events.csv", csv))
}

fn field(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\"\""))
}
