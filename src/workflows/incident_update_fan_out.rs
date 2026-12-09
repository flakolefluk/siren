use laravel::db::{self, values};
use laravel::queue::Queueable;
use laravel::workflow::{Run, workflow};

use crate::jobs::DeliverNotification;
use crate::models::{Delivery, DeliveryStatus, Incident, IncidentService, IncidentUpdate, Subscription};

#[derive(Queueable)]
pub struct IncidentUpdateFanOut {
    pub update_id: i64,
}

#[workflow(name = "incidents.update-fanout")]
impl IncidentUpdateFanOut {
    async fn handle(self, run: &Run) -> laravel::Result<()> {
        let prepared = run.step("prepare deliveries", self.prepare_deliveries()).await?;

        if prepared > 0 {
            tracing::info!(
                update_id = self.update_id,
                deliveries = prepared,
                "prepared incident update deliveries"
            );
        }

        run.step("enqueue notifications", self.enqueue_deliveries()).await?;

        Ok(())
    }

    async fn prepare_deliveries(&self) -> laravel::Result<usize> {
        let update = IncidentUpdate::find_or_fail(self.update_id).await?;
        let incident = Incident::find_or_fail(update.incident_id).await?;

        let subscriptions = Subscription::query()
            .filter(Subscription::team_id.eq(incident.team_id))
            .filter(Subscription::verified_at.is_not_null())
            .get()
            .await?;

        let affected_service_ids: Vec<i64> = IncidentService::query()
            .filter(IncidentService::incident_id.eq(incident.id))
            .get()
            .await?
            .into_iter()
            .map(|impact| impact.service_id)
            .collect();

        let subscriptions: Vec<Subscription> = subscriptions
            .into_iter()
            .filter(|subscription| match subscription.service_id {
                Some(service_id) => affected_service_ids.is_empty() || affected_service_ids.contains(&service_id),
                None => true,
            })
            .collect();

        let mut created = 0;

        for chunk in subscriptions.chunks(500) {
            let now = laravel::now();

            let rows: Vec<_> = chunk
                .iter()
                .map(|subscription| {
                    values! {
                        subscription_id: subscription.id,
                        incident_update_id: self.update_id,
                        channel: subscription.channel.as_str(),
                        status: DeliveryStatus::Pending.as_str(),
                        idempotency_key: format!(
                            "incident-update:{}:subscription:{}",
                            self.update_id, subscription.id
                        ),
                        created_at: now.clone(),
                        updated_at: now.clone(),
                    }
                })
                .collect();

            created += db::table("deliveries").insert_or_ignore(rows).await? as usize;
        }

        Ok(created)
    }

    async fn enqueue_deliveries(&self) -> laravel::Result<usize> {
        let deliveries = Delivery::query()
            .filter(Delivery::incident_update_id.eq(self.update_id))
            .filter(Delivery::status.eq(DeliveryStatus::Pending))
            .get()
            .await?;

        if deliveries.is_empty() {
            return Ok(0);
        }

        let jobs = deliveries.into_iter().map(|delivery| DeliverNotification {
            delivery_id: delivery.id,
        });

        let ids = laravel::queue::bulk(jobs).on_queue("notifications").await?;

        Ok(ids.len())
    }
}
