use laravel::console::{Console, command};
use laravel::prelude::*;
use laravel::time::ToSpan;

use crate::config::services::Audit;
use crate::models::AuditEvent;

#[command("audit:prune")]
pub async fn prune(console: &mut Console) -> laravel::Result<()> {
    let retention_days = laravel::config().section::<Audit>().retention_days;
    let cutoff = laravel::now().timestamp().minus(retention_days.days());

    let deleted = AuditEvent::query()
        .filter(AuditEvent::created_at.lt(cutoff))
        .delete()
        .await?;

    console.success(format!(
        "Pruned {deleted} audit events older than {retention_days} days."
    ));

    Ok(())
}
