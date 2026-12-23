use laravel::feature;
use laravel::mail::{self, Message};
use laravel::model::update;
use laravel::prelude::*;
use laravel::queue::{Queueable, job};

use crate::features;
use crate::models::{Channel, Delivery, DeliveryStatus, Incident, IncidentUpdate, Subscriber, Subscription};
use crate::services::sms::SmsSender;

#[derive(Queueable)]
pub struct DeliverNotification {
    pub delivery_id: i64,
}

#[job(
    queue = "notifications",
    tries = 3,
    backoff = [10.seconds(), 1.minutes()],
    timeout = 30.seconds()
)]
impl DeliverNotification {
    async fn handle(self, sms: Inject<SmsSender>) -> laravel::Result<()> {
        let mut delivery = Delivery::find_or_fail(self.delivery_id).await?;

        if delivery.status == DeliveryStatus::Sent {
            return Ok(());
        }

        let subscription = Subscription::find_or_fail(delivery.subscription_id).await?;
        let subscriber = Subscriber::find_or_fail(subscription.subscriber_id).await?;

        if subscriber.verified_at.is_none() {
            return Ok(());
        }

        let update = IncidentUpdate::find_or_fail(delivery.incident_update_id).await?;
        let incident = Incident::find_or_fail(update.incident_id).await?;

        match delivery.channel {
            Channel::Email => {
                let Some(email) = subscriber.email.as_deref() else {
                    return Ok(());
                };

                mail::to(email)
                    .send(
                        Message::new()
                            .subject(format!("{}: {:?}", incident.title, update.status))
                            .text(format!("{}\n\n{}", incident.title, update.body))
                            // Stable across retries; the Resend transport sends it as the HTTP key.
                            .header("Idempotency-Key", format!("delivery:{}", delivery.id)),
                    )
                    .await?;
            }
            Channel::Sms => {
                if !feature::active(features::sms_notifications).await? {
                    return Ok(());
                }

                let Some(phone) = subscriber.phone.as_deref() else {
                    return Ok(());
                };

                sms.send(
                    phone,
                    &format!("{}: {:?}\n\n{}", incident.title, update.status, update.body),
                )
                .await?;
            }
        }

        update!(delivery {
            status: DeliveryStatus::Sent,
            sent_at: Some(laravel::now()),
        })
        .await?;

        Ok(())
    }
}
