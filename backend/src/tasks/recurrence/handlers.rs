//! HTTP handlers for recurring tasks. Reading needs `work.view` and access to
//! the task; setting or stopping a rule needs the rights to edit the task.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::{
    dto::{RecurrenceRequest, RecurrenceResponse},
    service::RecurrenceService,
};
use crate::{
    auth::{Authorized, require::ViewWork},
    error::AppResult,
    http::{extract::ApiJson, paths},
    tasks::service::TaskEditor,
    workspaces::model::Viewer,
};

/// The task's recurrence, or `null` when it does not repeat. `404` if the
/// task is not visible.
#[utoipa::path(
    get, path = paths::recurrence::TASK_RECURRENCE, tag = "recurrence",
    params(("id" = Uuid, Path, description = "Task id")),
    responses((status = 200, body = Option<RecurrenceResponse>), (status = 401), (status = 404))
)]
pub async fn get(
    State(recurrence): State<RecurrenceService>,
    caller: Authorized<ViewWork>,
    Path(task_id): Path<Uuid>,
) -> AppResult<Json<Option<RecurrenceResponse>>> {
    let view = recurrence.get(Viewer::of(&caller.session), task_id).await?;
    Ok(Json(view.map(Into::into)))
}

/// Sets the task's rule. On a task that is not repeating yet, this starts a
/// series with the task as its first occurrence (`201`). On a task in a
/// series, it changes the series' rule (`200`). Needs a start or due date
/// (`422`), a top-level task (`409` for a subtask), and an active task (`409`).
#[utoipa::path(
    put, path = paths::recurrence::TASK_RECURRENCE, tag = "recurrence",
    params(("id" = Uuid, Path, description = "Task id")),
    request_body = RecurrenceRequest,
    responses(
        (status = 200, body = RecurrenceResponse), (status = 201, body = RecurrenceResponse),
        (status = 401), (status = 403), (status = 404),
        (status = 409, description = "Subtask, archived task or group, or no latest occurrence"),
        (status = 422, description = "Invalid rule, or no start or due date"),
    )
)]
pub async fn set(
    State(recurrence): State<RecurrenceService>,
    caller: Authorized<ViewWork>,
    Path(task_id): Path<Uuid>,
    ApiJson(body): ApiJson<RecurrenceRequest>,
) -> AppResult<(StatusCode, Json<RecurrenceResponse>)> {
    let editor = TaskEditor::of(&caller.session);
    let (view, created) = recurrence.set(editor, task_id, body).await?;
    let status = if created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((status, Json(view.into())))
}

/// Stops the task's series: no more occurrences are created. Existing tasks
/// stay as they are.
#[utoipa::path(
    delete, path = paths::recurrence::TASK_RECURRENCE, tag = "recurrence",
    params(("id" = Uuid, Path, description = "Task id")),
    responses(
        (status = 204), (status = 401), (status = 403), (status = 404),
        (status = 409, description = "The task's group is archived"),
    )
)]
pub async fn stop(
    State(recurrence): State<RecurrenceService>,
    caller: Authorized<ViewWork>,
    Path(task_id): Path<Uuid>,
) -> AppResult<StatusCode> {
    recurrence
        .stop(TaskEditor::of(&caller.session), task_id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
