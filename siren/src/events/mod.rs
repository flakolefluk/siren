use laravel::event::Event;

mod incident_updated;

pub use incident_updated::IncidentUpdated;

#[derive(Event)]
pub struct ExampleEvent {
    pub id: u64,
}
