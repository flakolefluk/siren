use laravel::queue::Queueable;
use laravel::time::ToSpan;
use laravel::workflow::{Run, workflow};

use crate::models::{Subscriber, Subscription};

#[derive(Queueable)]
pub struct SubscriberVerification {
    pub subscription_id: i64,
}

#[workflow(name = "subscribers.verify")]
impl SubscriberVerification {
    async fn handle(self, run: &Run) -> laravel::Result<()> {
        run.sleep(48.hours()).named("verification window").await?;
        run.step("expire unverified subscription", self.expire()).await?;

        Ok(())
    }

    async fn expire(&self) -> laravel::Result<()> {
        let Some(subscription) = Subscription::find(self.subscription_id).await? else {
            return Ok(());
        };

        if subscription.verified_at.is_some() {
            return Ok(());
        }

        if let Some(subscriber) = Subscriber::find(subscription.subscriber_id).await? {
            let remaining = Subscription::query()
                .filter(Subscription::subscriber_id.eq(subscriber.id))
                .filter(Subscription::verified_at.is_not_null())
                .count()
                .await?;

            if remaining == 0 {
                Subscriber::query()
                    .filter(Subscriber::id.eq(subscriber.id))
                    .delete()
                    .await?;
            }
        }

        Subscription::query()
            .filter(Subscription::id.eq(self.subscription_id))
            .delete()
            .await?;

        tracing::info!(
            subscription_id = self.subscription_id,
            "expired unverified subscription"
        );

        Ok(())
    }
}
