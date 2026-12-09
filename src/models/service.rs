use laravel::auth::{Access, policy};
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Membership, Team, User};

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
    pub group_name: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct ServicePolicy;

#[policy]
impl ServicePolicy {
    pub async fn view(user: &User, service: &Service) -> laravel::Result<Access> {
        match Membership::role_for(user.id, service.team_id).await? {
            Some(_) => Ok(Access::allow()),
            None => Ok(Access::deny_as_not_found()),
        }
    }

    pub async fn update(user: &User, service: &Service) -> laravel::Result<Access> {
        match Membership::role_for(user.id, service.team_id).await? {
            Some(role) if role.can_update_incidents() => Ok(Access::allow()),
            Some(_) => Ok(Access::deny("Viewers cannot manage services.")),
            None => Ok(Access::deny_as_not_found()),
        }
    }

    pub async fn create(user: &User, team: &Team) -> laravel::Result<Access> {
        match Membership::role_for(user.id, team.id).await? {
            Some(role) if role.can_update_incidents() => Ok(Access::allow()),
            Some(_) => Ok(Access::deny("Viewers cannot manage services.")),
            None => Ok(Access::deny_as_not_found()),
        }
    }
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
            group_name: None::<String>,
        })
    }

    pub fn for_team(self, team_id: i64) -> Self {
        self.state(move |service, _| service.team_id(team_id))
    }

    pub fn degraded(self) -> Self {
        self.state(|service, _| service.status(ServiceStatus::Degraded))
    }
}
