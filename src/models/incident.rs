use laravel::auth::{Access, policy};
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::search::Searchable;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Membership, Team, User};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum IncidentStatus {
    Investigating,
    Identified,
    Monitoring,
    Resolved,
}

impl IncidentStatus {
    pub fn can_transition_to(self, next: Self) -> bool {
        matches!(
            (self, next),
            (Self::Investigating, Self::Identified)
                | (Self::Investigating, Self::Monitoring)
                | (Self::Investigating, Self::Resolved)
                | (Self::Identified, Self::Monitoring)
                | (Self::Identified, Self::Resolved)
                | (Self::Monitoring, Self::Resolved)
        )
    }

    pub fn is_resolved(self) -> bool {
        matches!(self, Self::Resolved)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Investigating => "investigating",
            Self::Identified => "identified",
            Self::Monitoring => "monitoring",
            Self::Resolved => "resolved",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Impact {
    Minor,
    Major,
    Critical,
}

#[model(searchable(embedding(dimensions = 1536)))]
pub struct Incident {
    pub id: i64,
    #[search(filterable)]
    pub team_id: i64,
    #[search(weight = 3)]
    pub title: String,
    #[default]
    #[search(full_text)]
    pub summary: String,
    pub status: IncidentStatus,
    pub impact: Impact,
    pub started_at: Timestamp,
    pub resolved_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Searchable for Incident {}

pub struct IncidentPolicy;

#[policy]
impl IncidentPolicy {
    pub async fn create(user: &User, team: &Team) -> laravel::Result<Access> {
        match Membership::role_for(user.id, team.id).await? {
            Some(role) if role.can_update_incidents() => Ok(Access::allow()),
            Some(_) => Ok(Access::deny("Viewers cannot declare incidents.")),
            None => Ok(Access::deny_as_not_found()),
        }
    }

    pub async fn view(user: &User, incident: &Incident) -> laravel::Result<Access> {
        match Membership::role_for(user.id, incident.team_id).await? {
            Some(_) => Ok(Access::allow()),
            None => Ok(Access::deny_as_not_found()),
        }
    }

    pub async fn update(user: &User, incident: &Incident) -> laravel::Result<Access> {
        match Membership::role_for(user.id, incident.team_id).await? {
            Some(role) if role.can_update_incidents() => Ok(Access::allow()),
            Some(_) => Ok(Access::deny("Viewers cannot update incidents.")),
            None => Ok(Access::deny_as_not_found()),
        }
    }
}

#[factory(Incident)]
pub struct IncidentFactory;

impl IncidentFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Incident> {
        create!(Incident {
            team_id: 1,
            title: fake.sentence(),
            summary: fake.sentence(),
            status: IncidentStatus::Investigating,
            impact: Impact::Minor,
            started_at: laravel::now(),
            resolved_at: None::<Timestamp>,
        })
    }

    pub fn for_team(self, team_id: i64) -> Self {
        self.state(move |incident, _| incident.team_id(team_id))
    }

    pub fn resolved(self) -> Self {
        self.state(|incident, _| {
            incident
                .status(IncidentStatus::Resolved)
                .resolved_at(Some(laravel::now()))
        })
    }
}
