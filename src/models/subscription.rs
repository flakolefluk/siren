use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Channel {
    Email,
    Sms,
}

impl Channel {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Email => "email",
            Self::Sms => "sms",
        }
    }
}

#[model]
pub struct Subscription {
    pub id: i64,
    pub subscriber_id: i64,
    pub team_id: i64,
    pub service_id: Option<i64>,
    pub channel: Channel,
    pub verified_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Subscription)]
pub struct SubscriptionFactory;

impl SubscriptionFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Subscription> {
        create!(Subscription {
            subscriber_id: 1,
            team_id: 1,
            service_id: None::<i64>,
            channel: Channel::Email,
            verified_at: Some(laravel::now()),
        })
    }

    pub fn for_team(self, team_id: i64) -> Self {
        self.state(move |subscription, _| subscription.team_id(team_id))
    }

    pub fn for_subscriber(self, subscriber_id: i64) -> Self {
        self.state(move |subscription, _| subscription.subscriber_id(subscriber_id))
    }
}
