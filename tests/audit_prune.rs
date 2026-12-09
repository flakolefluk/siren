use app::models::{AuditEvent, Team};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

#[laravel::test]
async fn audit_prune_removes_only_events_past_the_retention_window(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;

    let old = create!(AuditEvent {
        team_id: team.id,
        actor_id: None::<i64>,
        action: "incident.declared".to_owned(),
        subject_type: "incident".to_owned(),
        subject_id: 1,
        metadata: None::<String>,
        created_at: laravel::now().timestamp().minus(400.days()),
    })
    .await?;

    let recent = create!(AuditEvent {
        team_id: team.id,
        actor_id: None::<i64>,
        action: "incident.declared".to_owned(),
        subject_type: "incident".to_owned(),
        subject_id: 2,
        metadata: None::<String>,
    })
    .await?;

    app.command("audit:prune")
        .await
        .assert_successful()
        .assert_error_output_contains("Pruned 1 audit events");

    assert!(AuditEvent::find(old.id).await?.is_none());
    assert!(AuditEvent::find(recent.id).await?.is_some());

    Ok(())
}
