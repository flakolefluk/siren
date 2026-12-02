use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ServiceStatus {
    Operational,
    Degraded,
    MajorOutage,
    Maintenance,
}

#[model]
pub struct Service {
    pub id: i64,
    pub team_id: i64,
    pub name: String,
    pub status: ServiceStatus,
    pub position: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Service)]
pub struct ServiceFactory;

impl ServiceFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Service> {
        create!(Service {
            team_id: 1,
            name: fake.word(),
            status: ServiceStatus::Operational,
            position: 0,
        })
    }

    pub fn for_team(self, team_id: i64) -> Self {
        self.state(move |service, _| service.team_id(team_id))
    }

    pub fn degraded(self) -> Self {
        self.state(|service, _| service.status(ServiceStatus::Degraded))
    }
}
