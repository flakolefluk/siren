use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PostmortemStatus {
    Draft,
    InReview,
    Published,
}

#[model]
pub struct Postmortem {
    pub id: i64,
    pub incident_id: i64,
    pub author_id: Option<i64>,
    pub status: PostmortemStatus,
    pub body: String,
    pub html: String,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Postmortem)]
pub struct PostmortemFactory;

impl PostmortemFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Postmortem> {
        create!(Postmortem {
            incident_id: 1,
            author_id: None::<i64>,
            status: PostmortemStatus::Draft,
            body: fake.sentence(),
            html: String::new(),
            published_at: None::<Timestamp>,
        })
    }

    pub fn for_incident(self, incident_id: i64) -> Self {
        self.state(move |postmortem, _| postmortem.incident_id(incident_id))
    }
}
