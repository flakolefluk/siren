use laravel::event::Event;

use crate::models::{Impact, IncidentStatus};

#[derive(Event)]
#[event(broadcast(public = "status-page.{team_id}"))]
pub struct IncidentUpdated {
    pub team_id: i64,
    pub incident_id: i64,
    pub title: String,
    pub status: IncidentStatus,
    pub impact: Impact,
}
