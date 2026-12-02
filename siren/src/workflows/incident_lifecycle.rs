use laravel::queue::Queueable;
use laravel::time::ToSpan;
use laravel::workflow::{Run, Token, workflow};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum LifecycleDecision {
    Approved,
    Rejected,
}

pub fn postmortem_decision(incident_id: i64) -> Token<LifecycleDecision> {
    Token::new(format!("incidents.{incident_id}.postmortem"))
}

#[derive(Queueable)]
pub struct IncidentLifecycle {
    pub incident_id: i64,
}

#[workflow(name = "incidents.lifecycle")]
impl IncidentLifecycle {
    async fn handle(self, run: &Run) -> laravel::Result<()> {
        run.step("alert responders", self.alert_responders()).await?;

        run.sleep(30.minutes()).named("first update reminder").await?;
        run.step("request update", self.request_update()).await?;

        run.sleep(24.hours()).named("postmortem grace period").await?;
        run.step("create postmortem reminder", self.create_postmortem_reminder())
            .await?;

        let decision = run
            .wait_for(postmortem_decision(self.incident_id))
            .timeout(7.days())
            .await?;

        match decision {
            Some(LifecycleDecision::Approved) => {
                run.step("close lifecycle", self.close()).await?;
            }
            Some(LifecycleDecision::Rejected) => {
                run.step("reopen postmortem", self.reopen()).await?;
            }
            None => {
                run.step("escalate postmortem", self.escalate()).await?;
            }
        }

        Ok(())
    }

    async fn alert_responders(&self) -> laravel::Result<()> {
        tracing::info!(incident_id = self.incident_id, "incident lifecycle started");

        Ok(())
    }

    async fn request_update(&self) -> laravel::Result<()> {
        tracing::info!(incident_id = self.incident_id, "asking responders for an update");

        Ok(())
    }

    async fn create_postmortem_reminder(&self) -> laravel::Result<()> {
        tracing::info!(incident_id = self.incident_id, "creating postmortem reminder");

        Ok(())
    }

    async fn close(&self) -> laravel::Result<()> {
        tracing::info!(incident_id = self.incident_id, "incident lifecycle closed");

        Ok(())
    }

    async fn reopen(&self) -> laravel::Result<()> {
        tracing::info!(
            incident_id = self.incident_id,
            "postmortem rejected; requesting changes"
        );

        Ok(())
    }

    async fn escalate(&self) -> laravel::Result<()> {
        tracing::warn!(incident_id = self.incident_id, "postmortem approval timed out");

        Ok(())
    }
}
