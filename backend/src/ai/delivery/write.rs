//! The background part: ask the AI, save the doc, announce it, and record how the run ended.

use uuid::Uuid;

use super::{Requester, Services, SprintRow, announce::announce, runs, text};
use crate::{
    ai::{
        client::{self, Prompt},
        model::AiConfig,
    },
    docs::{
        DocService,
        values::{DocName, PageBody, PageTitle},
    },
    error::{AppError, AppResult},
    groups::model::Group,
    workspaces::model::Viewer,
};

/// Everything the background writer needs, prepared while the request was checked.
pub(super) struct Job {
    pub run_id: Uuid,
    pub requester: Requester,
    pub space_id: Uuid,
    pub group: Group,
    pub sprints: Vec<SprintRow>,
    pub sprint_id: Option<Uuid>,
    pub name: String,
    pub system: String,
    pub input: String,
    pub task_count: usize,
    pub announce: bool,
    pub config: AiConfig,
}

pub(super) async fn run(services: Services, job: Job) {
    let run_id = job.run_id;
    let outcome = match write(&services, &job).await {
        Ok((doc_id, announced)) => runs::finish(&services.db, run_id, doc_id, announced).await,
        Err(error) => {
            let message = match error {
                AppError::Conflict(message) => message,
                AppError::Validation(_) => "The written document could not be saved.".to_owned(),
                error => {
                    tracing::error!(?error, %run_id, "delivery document failed");
                    "Something went wrong while saving the document.".to_owned()
                }
            };
            runs::fail(&services.db, run_id, &message).await
        }
    };
    if let Err(error) = outcome {
        tracing::error!(%error, %run_id, "could not record the end of an AI run");
    }
}

async fn write(services: &Services, job: &Job) -> AppResult<(Uuid, bool)> {
    let written = client::complete(
        &job.config,
        Prompt {
            system: &job.system,
            user: &job.input,
            max_tokens: 16_000,
        },
    )
    .await?;
    let markdown = text::tidy(&written);
    let viewer = job.requester.viewer;
    let doc_name =
        DocName::parse(&job.name).map_err(|message| AppError::field("title", message))?;
    let title = PageTitle::parse(&job.name).map_err(|message| AppError::field("title", message))?;
    let doc = services
        .docs
        .create(
            viewer,
            job.space_id,
            &doc_name,
            Some(job.group.id),
            job.sprint_id,
            None,
        )
        .await?;
    if let Err(AppError::Validation(_)) =
        create_page(&services.docs, viewer, doc.id, &title, &markdown).await
    {
        // Raw HTML or a link the backend does not allow: retry once with those taken out.
        create_page(
            &services.docs,
            viewer,
            doc.id,
            &title,
            &text::sanitize(&markdown),
        )
        .await?;
    }
    tracing::info!(doc_id = %doc.id, run_id = %job.run_id, provider = job.config.provider.as_str(),
        model = %job.config.model, "delivery document written");
    let announced = job.announce && announce(&services.chat, job, doc.id).await;
    Ok((doc.id, announced))
}

async fn create_page(
    docs: &DocService,
    viewer: Viewer,
    doc_id: Uuid,
    title: &PageTitle,
    markdown: &str,
) -> AppResult<()> {
    let body = PageBody::parse(markdown).map_err(|message| AppError::field("body", message))?;
    docs.create_page(viewer, doc_id, title, &body, None).await?;
    Ok(())
}
