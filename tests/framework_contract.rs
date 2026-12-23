use app::actions;
use app::jobs::DeliverNotification;
use app::models::{
    Incident, IncidentPolicy, IncidentStatus, Membership, Role, Service, ServicePolicy, Team, TeamPolicy, User,
};
use app::workflows::{IncidentLifecycle, LifecycleDecision, postmortem_decision};
use laravel::model::update;
use laravel::queue;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

async fn member(team_id: i64, role: Role) -> laravel::Result<User> {
    let user = User::factory().create().await?;

    Membership::factory()
        .for_team(team_id)
        .for_user(user.id)
        .state(move |membership, _| membership.role(role))
        .create()
        .await?;

    Ok(user)
}

#[laravel::test]
async fn routes_and_health_endpoint_match_the_application_contract(app: Application) {
    let routes = app.command("route:list --json").await;
    routes.assert_successful();
    let listed = routes.output();

    for uri in [
        "/",
        "/login",
        "/register",
        "/verify-email",
        "/app/incidents",
        "/app/incidents/{incident}",
        "/app/services/{service}",
        "/app/settings/members/{membership}",
        "/app/api/incidents/{incident}",
        "/subscribe/verify/{subscription}",
        "/{team}/events",
        "/status-version",
        "/{team}/status-version",
        "/api/version",
        "/api/incidents/{incident}",
        "/broadcasting/auth",
        "/_workflow/resume",
        "/api/{fallback}",
        "/{fallback}",
    ] {
        let needle = format!(r#""uri":"{uri}""#);

        assert!(listed.contains(&needle), "route:list is missing {uri}\n{listed}");
    }

    app.get("/up").await.assert_ok();
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION }));
    app.get("/app/incidents").await.assert_redirect_to("/login");
    app.get("/api/incidents").await.assert_unauthorized();
    app.get("/missing-page").await.assert_not_found();
}

#[laravel::test]
async fn models_support_factories_queries_updates_and_deletes(_app: Application) -> laravel::Result<()> {
    let team = Team::factory()
        .state(|team, _| team.name("Contract Team"))
        .create()
        .await?;
    let other_team = Team::factory().create().await?;

    let incident = Incident::factory()
        .for_team(team.id)
        .state(|incident, _| incident.title("Contract incident"))
        .create()
        .await?;

    Incident::factory()
        .for_team(team.id)
        .state(|incident, _| incident.title("Second incident"))
        .create()
        .await?;

    Incident::factory().for_team(other_team.id).create().await?;

    let found = Incident::query()
        .filter(Incident::team_id.eq(team.id))
        .filter(Incident::title.eq("Contract incident"))
        .first()
        .await?
        .expect("the filtered incident was found");

    assert_eq!(found.id, incident.id);
    assert_eq!(found.status, IncidentStatus::Investigating);

    let count = Incident::query().filter(Incident::team_id.eq(team.id)).count().await?;
    assert_eq!(count, 2);

    let mut found = found;
    update!(found {
        status: IncidentStatus::Resolved,
        resolved_at: Some(laravel::now()),
    })
    .await?;

    let reloaded = Incident::find_or_fail(incident.id).await?;
    assert_eq!(reloaded.status, IncidentStatus::Resolved);
    assert!(reloaded.resolved_at.is_some());

    Incident::query().filter(Incident::id.eq(incident.id)).delete().await?;
    assert!(Incident::find(incident.id).await?.is_none());

    let owner = member(team.id, Role::Owner).await?;
    assert_eq!(Membership::role_for(owner.id, team.id).await?, Some(Role::Owner));

    Ok(())
}

#[laravel::test]
async fn policies_enforce_membership_and_roles(_app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let other_team = Team::factory().create().await?;
    let owner = member(team.id, Role::Owner).await?;
    let viewer = member(team.id, Role::Viewer).await?;
    let outsider = User::factory().create().await?;
    let incident = Incident::factory().for_team(team.id).create().await?;
    let other_incident = Incident::factory().for_team(other_team.id).create().await?;
    let service = Service::factory().for_team(team.id).create().await?;

    assert!(IncidentPolicy::view(&owner, &incident).await?.allowed());
    assert!(IncidentPolicy::update(&owner, &incident).await?.allowed());
    assert!(IncidentPolicy::create(&owner, &team).await?.allowed());
    assert!(IncidentPolicy::view(&viewer, &incident).await?.allowed());
    assert!(!IncidentPolicy::update(&viewer, &incident).await?.allowed());
    assert!(!IncidentPolicy::create(&viewer, &team).await?.allowed());
    assert!(!IncidentPolicy::view(&outsider, &incident).await?.allowed());
    assert!(!IncidentPolicy::view(&owner, &other_incident).await?.allowed());

    assert!(TeamPolicy::view(&owner, &team).await?.allowed());
    assert!(TeamPolicy::update(&owner, &team).await?.allowed());
    assert!(TeamPolicy::view(&viewer, &team).await?.allowed());
    assert!(!TeamPolicy::update(&viewer, &team).await?.allowed());
    assert!(!TeamPolicy::view(&outsider, &team).await?.allowed());

    assert!(ServicePolicy::view(&owner, &service).await?.allowed());
    assert!(ServicePolicy::update(&owner, &service).await?.allowed());
    assert!(ServicePolicy::create(&owner, &team).await?.allowed());
    assert!(ServicePolicy::view(&viewer, &service).await?.allowed());
    assert!(!ServicePolicy::update(&viewer, &service).await?.allowed());
    assert!(!ServicePolicy::create(&viewer, &team).await?.allowed());
    assert!(!ServicePolicy::view(&outsider, &service).await?.allowed());

    Ok(())
}

#[laravel::test]
async fn workflows_persist_steps_sleeps_waits_and_resumes(app: Application) -> laravel::Result<()> {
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
    run.assert_step_tries("close lifecycle", 1);

    Ok(())
}

#[laravel::test]
async fn queued_jobs_are_dispatched_through_the_queue_contract(_app: Application) -> laravel::Result<()> {
    let queue = queue::fake();

    DeliverNotification { delivery_id: 42 }.dispatch().await?;

    queue.assert_pushed_times::<DeliverNotification>(1);
    queue.assert_pushed_where::<DeliverNotification>(|job| job.delivery_id == 42 && job.queue() == "notifications");

    Ok(())
}

#[laravel::test]
async fn inertia_pages_render_shared_props_and_partial_reloads(app: Application) -> laravel::Result<()> {
    let team = Team::factory()
        .state(|team, _| team.name("Contract Team"))
        .create()
        .await?;
    let owner = member(team.id, Role::Owner).await?;

    Incident::factory()
        .for_team(team.id)
        .state(|incident, _| incident.title("Contract incident"))
        .create()
        .await?;

    let page = app
        .get("/app/incidents")
        .acting_as(&owner)
        .with_session(json!({ "status": "Saved" }))
        .await
        .assert_inertia();

    page.component("Incidents/Index")
        .equals("name", laravel::config().app.name.clone())
        .equals("status", "Saved")
        .equals("team.name", "Contract Team")
        .equals("can_update", true)
        .has_count("incidents", 1)
        .first("incidents", |incident| {
            incident.equals("title", "Contract incident").etc()
        });

    page.reload_only(&["team"])
        .await
        .equals("team.name", "Contract Team")
        .missing("incidents");

    Ok(())
}

#[laravel::test]
async fn inertia_root_view_exposes_runtime_reverb_config(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let owner = member(team.id, Role::Owner).await?;

    let page = app.get("/app/incidents").acting_as(&owner).await;
    page.assert_ok()
        .assert_see("window.__SIREN_REVERB__")
        .assert_see(r#"\u0022wsHost\u0022:\u0022localhost\u0022"#)
        .assert_see(r#"\u0022wsPort\u0022:8080"#)
        .assert_see(r#"\u0022forceTLS\u0022:false"#);

    Ok(())
}

#[laravel::test]
async fn validation_errors_follow_web_and_json_contracts(app: Application) -> laravel::Result<()> {
    app.post("/register")
        .from("/register")
        .form([
            ("name", ""),
            ("email", "not-an-email"),
            ("password", "short"),
            ("password_confirmation", "different"),
        ])
        .await
        .assert_redirect_back_with_errors(&["name", "email", "password"]);

    let team = Team::factory().create().await?;
    let owner = member(team.id, Role::Owner).await?;
    let token = actions::tokens::issue(owner).await?;

    app.post("/api/incidents")
        .token(&token)
        .json(json!({ "title": "", "impact": "major" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["title"]);

    Ok(())
}
