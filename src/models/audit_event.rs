use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "audit_events")]
pub struct AuditEvent {
    pub id: i64,
    pub team_id: i64,
    pub actor_id: Option<i64>,
    pub action: String,
    pub subject_type: String,
    pub subject_id: i64,
    pub metadata: Option<String>,
    pub created_at: Timestamp,
}
