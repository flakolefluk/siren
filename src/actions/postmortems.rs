use laravel::errors::Status;
use laravel::model::{create, update};
use laravel::workflow;

use crate::actions::audit;
use crate::models::{Incident, Postmortem, PostmortemStatus};
use crate::workflows::{LifecycleDecision, postmortem_decision};

#[derive(Debug, thiserror::Error, Status)]
#[error("Write a postmortem before publishing it.")]
#[status(422)]
pub struct PostmortemMissing;

pub async fn save(
    incident: &Incident,
    author_id: Option<i64>,
    markdown: &str,
    submit_for_review: bool,
) -> laravel::Result<Postmortem> {
    let html = markdown::to_html(markdown);
    let status = if submit_for_review {
        PostmortemStatus::InReview
    } else {
        PostmortemStatus::Draft
    };

    let postmortem = match Postmortem::query()
        .filter(Postmortem::incident_id.eq(incident.id))
        .first()
        .await?
    {
        Some(mut postmortem) => {
            let author_id = postmortem.author_id.or(author_id);

            update!(postmortem {
                author_id,
                status,
                body: markdown.to_owned(),
                html: html.clone(),
            })
            .await?;

            postmortem
        }
        None => {
            create!(Postmortem {
                incident_id: incident.id,
                author_id,
                status,
                body: markdown.to_owned(),
                html,
                published_at: None::<laravel::time::Timestamp>,
            })
            .await?
        }
    };

    audit::record(
        incident.team_id,
        author_id,
        "postmortem.saved",
        "postmortem",
        postmortem.id,
        Some(serde_json::json!({ "incident_id": incident.id, "status": status })),
    )
    .await?;

    Ok(postmortem)
}

pub async fn publish(incident: &Incident, actor_id: Option<i64>) -> laravel::Result<Postmortem> {
    let mut postmortem = Postmortem::query()
        .filter(Postmortem::incident_id.eq(incident.id))
        .first()
        .await?
        .ok_or(PostmortemMissing)?;

    update!(postmortem {
        status: PostmortemStatus::Published,
        published_at: Some(laravel::now()),
    })
    .await?;

    audit::record(
        incident.team_id,
        actor_id,
        "postmortem.published",
        "postmortem",
        postmortem.id,
        Some(serde_json::json!({ "incident_id": incident.id })),
    )
    .await?;

    workflow::resume(postmortem_decision(incident.id), LifecycleDecision::Approved).await?;

    Ok(postmortem)
}
