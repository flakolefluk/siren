use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct Subscriber {
    pub id: i64,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub verified_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Subscriber)]
pub struct SubscriberFactory;

impl SubscriberFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Subscriber> {
        create!(Subscriber {
            email: Some(fake.unique().email()),
            phone: None::<String>,
            verified_at: Some(laravel::now()),
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|subscriber, _| subscriber.verified_at(None::<Timestamp>))
    }
}
