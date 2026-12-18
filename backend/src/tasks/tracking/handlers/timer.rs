//! Timers: start one on a task, or stop a running one.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::{Reader, editor};
use crate::{
    error::AppResult,
    http::{extract::ApiJson, paths},
    tasks::tracking::{
        dto::{StartTimerRequest, TimeEntryResponse},
        service::TimeService,
    },
    workspaces::model::Viewer,
};

/// Starts a timer on the task. The caller's running timer, on any task, stops
/// first. `409` if the task is archived.
#[utoipa::path(
    post, path = paths::tracking::TASK_TIMER, tag = "time",
    params(("id" = Uuid, Path, description = "Task id")),
    request_body = StartTimerRequest,
    responses(
        (status = 201, body = TimeEntryResponse), (status = 401), (status = 404),
        (status = 409, description = "The task, group or workspace is archived"),
        (status = 422),
    )
)]
pub async fn start(
    State(time): State<TimeService>,
    caller: Reader,
    Path(task_id): Path<Uuid>,
    ApiJson(body): ApiJson<StartTimerRequest>,
) -> AppResult<(StatusCode, Json<TimeEntryResponse>)> {
    let note = body.into_note()?;
    let entry = time
        .start_timer(Viewer::of(&caller.session), task_id, note.as_deref())
        .await?;
    Ok((StatusCode::CREATED, Json(entry.into())))
}

/// Stops a running timer. The owner or a manager may (`403` otherwise). Works
/// on archived tasks, so a timer can always end.
#[utoipa::path(
    post, path = paths::tracking::ENTRY_STOP, tag = "time",
    params(("id" = Uuid, Path, description = "Time entry id")),
    responses(
        (status = 200, body = TimeEntryResponse), (status = 401), (status = 403),
        (status = 404), (status = 409, description = "The timer is already stopped"),
    )
)]
pub async fn stop(
    State(time): State<TimeService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> AppResult<Json<TimeEntryResponse>> {
    let entry = time.stop_timer(editor(&caller), id).await?;
    Ok(Json(entry.into()))
}
