use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Owner,
    Admin,
    Responder,
    Viewer,
}

impl Role {
    pub fn can_update_incidents(self) -> bool {
        matches!(self, Self::Owner | Self::Admin | Self::Responder)
    }

    pub fn can_manage_team(self) -> bool {
        matches!(self, Self::Owner | Self::Admin)
    }
}

#[model]
pub struct Membership {
    pub id: i64,
    pub team_id: i64,
    pub user_id: i64,
    pub role: Role,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Membership {
    pub async fn role_for(user_id: i64, team_id: i64) -> laravel::Result<Option<Role>> {
        let membership = Membership::query()
            .filter(Membership::user_id.eq(user_id))
            .filter(Membership::team_id.eq(team_id))
            .first()
            .await?;

        Ok(membership.map(|membership| membership.role))
    }
}

#[factory(Membership)]
pub struct MembershipFactory;

impl MembershipFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Membership> {
        create!(Membership {
            team_id: 1,
            user_id: 1,
            role: Role::Responder,
        })
    }

    pub fn for_team(self, team_id: i64) -> Self {
        self.state(move |membership, _| membership.team_id(team_id))
    }

    pub fn for_user(self, user_id: i64) -> Self {
        self.state(move |membership, _| membership.user_id(user_id))
    }

    pub fn viewer(self) -> Self {
        self.state(|membership, _| membership.role(Role::Viewer))
    }

    pub fn owner(self) -> Self {
        self.state(|membership, _| membership.role(Role::Owner))
    }
}
