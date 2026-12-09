use laravel::model::create;

use crate::models::AuditEvent;

pub async fn record(
    team_id: i64,
    actor_id: Option<i64>,
    action: &str,
    subject_type: &str,
    subject_id: i64,
    metadata: Option<serde_json::Value>,
) -> laravel::Result<AuditEvent> {
    let metadata = metadata.map(|value| value.to_string());

    create!(AuditEvent {
        team_id,
        actor_id,
        action: action.to_owned(),
        subject_type: subject_type.to_owned(),
        subject_id,
        metadata,
    })
    .await
}
