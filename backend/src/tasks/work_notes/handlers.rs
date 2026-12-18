//! Work note endpoints. Anyone who can see the task reads its notes; anyone who may edit it
//! adds one (against its current status).

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::repository::{self, WorkNoteResponse};
use crate::{
    auth::{
        Authorized,
        require::{UpdateAssignedTasks, ViewWork},
    },
    error::{AppError, AppResult},
    http::{extract::ApiJson, paths},
    state::AppState,
    tasks::{dto::requests::clean_work_note, service::UpdateTask},
};

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateWorkNoteRequest {
    /// What you did; 1 to 5000 characters.
    pub body: String,
}

#[utoipa::path(get, path = paths::work_notes::NOTES, tag = "tasks", params(("id" = Uuid, Path)),
    responses((status = 200, body = Vec<WorkNoteResponse>, description = "Newest first"), (status = 404)))]
pub async fn list(
    State(state): State<AppState>,
    caller: Authorized<ViewWork>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Vec<WorkNoteResponse>>> {
    state.tasks.get(caller.viewer(), id).await?;
    Ok(Json(repository::list(&state.db, id).await?))
}

#[utoipa::path(post, path = paths::work_notes::NOTES, tag = "tasks", params(("id" = Uuid, Path)),
    request_body = CreateWorkNoteRequest,
    responses((status = 201, body = Vec<WorkNoteResponse>, description = "The task's notes, newest first"), (status = 403), (status = 404), (status = 422)))]
pub async fn create(
    State(state): State<AppState>,
    caller: Authorized<UpdateAssignedTasks>,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<CreateWorkNoteRequest>,
) -> AppResult<(StatusCode, Json<Vec<WorkNoteResponse>>)> {
    let note =
        clean_work_note(Some(body.body)).map_err(|message| AppError::field("body", message))?;
    let command = UpdateTask {
        title: None,
        description: None,
        status_id: None,
        kind: None,
        priority: None,
        story_points: None,
        start_date: None,
        due_date: None,
        parent_task_id: None,
        work_note: note,
    };
    state
        .tasks
        .update(
            crate::tasks::service::TaskEditor::of(&caller.session),
            id,
            command,
        )
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(repository::list(&state.db, id).await?),
    ))
}
