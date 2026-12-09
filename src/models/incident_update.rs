use laravel::model::model;
use laravel::time::Timestamp;

use crate::models::incident::IncidentStatus;

#[model(table = "incident_updates")]
pub struct IncidentUpdate {
    pub id: i64,
    pub incident_id: i64,
    pub status: IncidentStatus,
    pub body: String,
    #[default]
    pub is_internal: bool,
    #[default]
    pub notify_subscribers: bool,
    pub published_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
