use laravel::console::{Console, command};

use crate::actions;
use crate::models::{Impact, Incident, IncidentStatus, Team};

#[command("incidents:declare")]
pub async fn declare(
    /// The team slug.
    team: String,
    /// The incident title.
    title: String,
    /// The impact: minor, major, or critical.
    #[arg(long, default_value = "minor")]
    impact: String,
    console: &mut Console,
) -> laravel::Result<()> {
    let Some(team) = Team::query().filter(Team::slug.eq(team.as_str())).first().await? else {
        return Err(laravel::Error::msg(format!("team `{team}` not found")));
    };

    let impact = match impact.as_str() {
        "minor" => Impact::Minor,
        "major" => Impact::Major,
        "critical" => Impact::Critical,
        value => return Err(laravel::Error::msg(format!("unknown impact `{value}`"))),
    };

    let incident = actions::incidents::declare(&team, &title, impact).await?;

    console.success(format!("Declared incident #{}: {}", incident.id, incident.title));

    Ok(())
}

#[command("incidents:update")]
pub async fn update(
    /// The incident ID.
    incident_id: i64,
    /// The new status: investigating, identified, monitoring, or resolved.
    status: String,
    /// The public update body.
    body: String,
    /// Record the update as an internal note that never appears publicly.
    #[arg(long, default_value = "false")]
    internal: bool,
    /// Skip notifying subscribers about this update.
    #[arg(long, default_value = "false")]
    no_notify: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let incident = Incident::find_or_fail(incident_id).await?;

    let status = match status.as_str() {
        "investigating" => IncidentStatus::Investigating,
        "identified" => IncidentStatus::Identified,
        "monitoring" => IncidentStatus::Monitoring,
        "resolved" => IncidentStatus::Resolved,
        value => return Err(laravel::Error::msg(format!("unknown status `{value}`"))),
    };

    let update = actions::incidents::publish_update_with(
        incident,
        status,
        body,
        actions::incidents::PublishOptions {
            is_internal: internal,
            notify_subscribers: !no_notify,
            actor_id: None,
        },
    )
    .await?;

    console.success(format!("Published update #{}", update.id));

    Ok(())
}
