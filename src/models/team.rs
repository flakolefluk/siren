use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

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
