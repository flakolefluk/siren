use app::actions;
use app::models::{Impact, Incident, Team};
use app::workflows::{IncidentLifecycle, LifecycleDecision, postmortem_decision};
use laravel::testing::prelude::*;
use laravel::workflow::{self, Resumed, Started};

#[laravel::test]
async fn the_lifecycle_sleeps_waits_for_approval_and_does_not_replay_steps(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let incident = Incident::factory().for_team(team.id).create().await?;

    let run = app
        .workflow(IncidentLifecycle {
            incident_id: incident.id,
        })
        .await;

    run.assert_step_ran("alert responders").assert_sleeping();

    app.travel(31.minutes());
    run.advance().await.assert_step_ran("request update").assert_sleeping();

    app.travel(24.hours());
    run.advance()
        .await
        .assert_step_ran("create postmortem reminder")
        .assert_waiting_for(postmortem_decision(incident.id));

    run.resume(postmortem_decision(incident.id), LifecycleDecision::Approved)
        .await
        .assert_step_ran("close lifecycle")
        .assert_completed();

    run.assert_step_tries("alert responders", 1);
    run.assert_step_tries("request update", 1);
    run.assert_step_tries("create postmortem reminder", 1);

    Ok(())
}

#[laravel::test]
async fn a_duplicate_start_returns_the_existing_run(_app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let incident = Incident::factory().for_team(team.id).create().await?;
    let key = format!("incident.{}.lifecycle", incident.id);

    let first = IncidentLifecycle {
        incident_id: incident.id,
    }
    .start()
    .unique(key.clone())
    .await?;

    let second = IncidentLifecycle {
        incident_id: incident.id,
    }
    .start()
    .unique(key)
    .await?;

    assert!(matches!(second, Started::Existing(_)));
    assert_eq!(first.id(), second.id());

    Ok(())
}

#[laravel::test]
async fn declaring_an_incident_starts_the_lifecycle(_app: Application) -> laravel::Result<()> {
    let workflows = workflow::fake();
    let team = Team::factory().create().await?;

    let incident = actions::incidents::declare(&team, "Elevated latency", Impact::Major).await?;

    workflows.assert_started::<IncidentLifecycle>();
    workflows.assert_started_where::<IncidentLifecycle>(|run| run.incident_id == incident.id);

    Ok(())
}

#[laravel::test]
async fn resuming_a_finished_lifecycle_is_a_no_op(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let incident = Incident::factory().for_team(team.id).create().await?;

    let run = app
        .workflow(IncidentLifecycle {
            incident_id: incident.id,
        })
        .await;

    app.travel(31.minutes());
    run.advance().await;

    app.travel(24.hours());
    run.advance().await;

    run.resume(postmortem_decision(incident.id), LifecycleDecision::Approved)
        .await
        .assert_completed();

    let resumed = workflow::resume(postmortem_decision(incident.id), LifecycleDecision::Approved).await?;

    assert!(matches!(resumed, Resumed::NotFound));

    Ok(())
}

#[laravel::test]
async fn an_unapproved_postmortem_escalates_after_seven_days(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let incident = Incident::factory().for_team(team.id).create().await?;

    let run = app
        .workflow(IncidentLifecycle {
            incident_id: incident.id,
        })
        .await;

    app.travel(31.minutes());
    run.advance().await;

    app.travel(24.hours());
    run.advance().await;

    app.travel(7.days());
    run.advance()
        .await
        .assert_step_ran("escalate postmortem")
        .assert_completed();

    Ok(())
}
