use std::time::Duration;

use laravel::db::{self, values};
use laravel::queue::Queueable;
use laravel::task;
use laravel::time::ExactDuration;
use laravel::workflow::{self, Run, workflow};

#[derive(Queueable)]
pub struct SpikeProbe {
    pub label: String,
}

#[workflow(name = "spike.probe")]
impl SpikeProbe {
    async fn handle(self, run: &Run) -> laravel::Result<()> {
        run.step("record external effect", self.record_effect()).await?;

        Ok(())
    }

    async fn record_effect(&self) -> laravel::Result<()> {
        let step = workflow::current_step();

        db::table("spike_probe_effects")
            .insert_or_ignore(values! {
                idempotency_key: step.key(),
                label: self.label.as_str(),
                created_at: laravel::now(),
            })
            .await?;

        if let Ok(milliseconds) = std::env::var("SIREN_SPIKE_CRASH_WINDOW_MS")
            && let Ok(milliseconds) = milliseconds.parse::<u64>()
        {
            task::sleep(ExactDuration::from(Duration::from_millis(milliseconds))).await;
        }

        Ok(())
    }
}
