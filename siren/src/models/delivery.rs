use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::subscription::Channel;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum DeliveryStatus {
    Pending,
    Sent,
    Failed,
}

impl DeliveryStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Sent => "sent",
            Self::Failed => "failed",
        }
    }
}

#[model(table = "deliveries")]
pub struct Delivery {
    pub id: i64,
    pub subscription_id: i64,
    pub incident_update_id: i64,
    pub channel: Channel,
    pub status: DeliveryStatus,
    pub idempotency_key: String,
    pub error: Option<String>,
    pub sent_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Delivery)]
pub struct DeliveryFactory;

impl DeliveryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Delivery> {
        create!(Delivery {
            subscription_id: 1,
            incident_update_id: 1,
            channel: Channel::Email,
            status: DeliveryStatus::Pending,
            idempotency_key: fake.alphanumeric(32),
            error: None::<String>,
            sent_at: None::<Timestamp>,
        })
    }
}
