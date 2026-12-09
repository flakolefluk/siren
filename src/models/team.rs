use laravel::auth::{Access, policy};
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Membership, User};

#[model(route_key = "slug")]
pub struct Team {
    pub id: i64,
    pub name: String,
    pub slug: String,
    #[default]
    pub accent_color: String,
    pub logo_url: Option<String>,
    pub support_url: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct TeamPolicy;

#[policy]
impl TeamPolicy {
    pub async fn view(user: &User, team: &Team) -> laravel::Result<Access> {
        match Membership::role_for(user.id, team.id).await? {
            Some(_) => Ok(Access::allow()),
            None => Ok(Access::deny_as_not_found()),
        }
    }

    pub async fn update(user: &User, team: &Team) -> laravel::Result<Access> {
        match Membership::role_for(user.id, team.id).await? {
            Some(role) if role.can_manage_team() => Ok(Access::allow()),
            Some(_) => Ok(Access::deny("Only owners and admins can change team settings.")),
            None => Ok(Access::deny_as_not_found()),
        }
    }
}

#[factory(Team)]
pub struct TeamFactory;

impl TeamFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Team> {
        create!(Team {
            name: fake.company(),
            slug: fake.unique().slug(),
        })
    }
}
