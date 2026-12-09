use laravel::model::model;
use laravel::time::Timestamp;

use crate::models::ServiceStatus;

#[model(table = "incident_services")]
pub struct IncidentService {
    pub id: i64,
    pub incident_id: i64,
    pub service_id: i64,
    pub status: ServiceStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
