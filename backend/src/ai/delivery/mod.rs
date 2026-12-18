//! The "opleverdocument": a delivery document for the client or product owner, written by the
//! configured AI from the work notes of the tasks that reached acceptance or done, saved as a doc
//! of the list (of the sprint, when there is one) and announced in the space's channel.
//!
//! Providers often take longer than the 30-second request timeout, so [`start`] checks the
//! selection, records a run and returns; [`write`] does the rest in the background.

mod announce;
mod prompt;
mod rows;
pub mod runs;
mod text;
mod write;

use sqlx::PgPool;
use uuid::Uuid;

use super::dto::{AiRunResponse, CreateDeliveryDocumentRequest};
use crate::{
    chat::ChatService,
    docs::{
        DocService,
        values::{DocName, PageTitle},
    },
    error::{AppError, AppResult},
    groups,
    settings::SettingsService,
    workspaces::{self, model::Viewer},
};
use prompt::{document_name, prompt_input, scope_label, system_prompt};
use rows::{SprintRow, TaskRow};

/// The services a delivery document touches.
#[derive(Clone)]
pub struct Services {
    pub db: PgPool,
    pub docs: DocService,
    pub chat: ChatService,
    pub settings: SettingsService,
}

/// Who asked for the document.
pub struct Requester {
    pub viewer: Viewer,
    pub name: String,
}

/// Checks the selection, records the run and starts writing in the background.
pub async fn start(
    services: Services,
    requester: Requester,
    request: CreateDeliveryDocumentRequest,
) -> AppResult<AiRunResponse> {
    request.validate()?;
    let viewer = requester.viewer;
    let db = &services.db;
    let config = services.settings.ai_config().await?.ok_or_else(|| {
        AppError::conflict("Set up an AI provider, model and API key in the AI settings first.")
    })?;
    let group =
        groups::repository::find_visible(db, request.group_id, viewer.user_id, viewer.sees_all)
            .await?
            .ok_or(AppError::NotFound)?;
    let space = workspaces::repository::find_visible(
        db,
        group.workspace_id,
        viewer.user_id,
        viewer.sees_all,
    )
    .await?
    .ok_or(AppError::NotFound)?;

    let mut sprint_ids = request.sprint_ids.clone();
    sprint_ids.sort();
    sprint_ids.dedup();
    let sprints = sqlx::query_file_as!(
        SprintRow,
        "queries/ai/delivery_sprints.sql",
        group.id,
        &sprint_ids
    )
    .fetch_all(db)
    .await?;
    if sprints.len() != sprint_ids.len() {
        return Err(AppError::field(
            "sprint_ids",
            "Choose sprints of the selected list.",
        ));
    }
    let tasks = sqlx::query_file_as!(
        TaskRow,
        "queries/ai/delivery_tasks.sql",
        group.id,
        &sprint_ids,
        request.include_backlog,
        &request.status_ids
    )
    .fetch_all(db)
    .await?;
    if tasks.is_empty() {
        return Err(AppError::conflict(
            "No tasks match this selection. Pick other sprints or statuses.",
        ));
    }

    let scope = scope_label(&sprints, request.include_backlog);
    let name = document_name(
        request.title.as_deref(),
        &group.name,
        &scope,
        request.language,
    );
    DocName::parse(&name).map_err(|message| AppError::field("title", message))?;
    PageTitle::parse(&name).map_err(|message| AppError::field("title", message))?;

    let id = Uuid::now_v7();
    let task_count = i32::try_from(tasks.len()).unwrap_or(i32::MAX);
    sqlx::query_file!(
        "queries/ai/insert_run.sql",
        id,
        viewer.user_id,
        space.id,
        group.id,
        name,
        scope.chars().take(300).collect::<String>(),
        config.provider.as_str(),
        config.model,
        task_count
    )
    .execute(db)
    .await?;

    let job = write::Job {
        run_id: id,
        requester,
        space_id: space.id,
        system: system_prompt(request.language),
        input: prompt_input(&space.name, &group, &sprints, &tasks, &request),
        sprint_id: match sprints.as_slice() {
            [only] => Some(only.id),
            _ => None,
        },
        announce: request.announce,
        name,
        group,
        sprints,
        task_count: tasks.len(),
        config,
    };
    tokio::spawn(write::run(services.clone(), job));

    runs::list(db, viewer.user_id, Some(id), 1)
        .await?
        .pop()
        .ok_or(AppError::NotFound)
}
