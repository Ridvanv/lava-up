//! Time entries: listing a task's, logging one by hand, editing and deleting.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::{Reader, editor};
use crate::{
    error::AppResult,
    http::{
        extract::{ApiJson, ApiQuery},
        paths,
    },
    pagination::{self, PageQuery, Paginated},
    tasks::tracking::{
        dto::{ManualEntryRequest, TimeEntryResponse, UpdateEntryRequest},
        service::TimeService,
    },
    workspaces::model::Viewer,
};

/// The task's time entries, oldest first, cursor-paginated. `404` if the task
/// is not visible.
#[utoipa::path(
    get, path = paths::tracking::TASK_ENTRIES, tag = "time",
    params(("id" = Uuid, Path, description = "Task id"), PageQuery),
    responses(
        (status = 200, body = Paginated<TimeEntryResponse>), (status = 401), (status = 404),
        (status = 422, description = "Invalid limit or cursor"),
    )
)]
pub async fn list_of_task(
    State(time): State<TimeService>,
    caller: Reader,
    Path(task_id): Path<Uuid>,
    ApiQuery(query): ApiQuery<PageQuery>,
) -> AppResult<Json<Paginated<TimeEntryResponse>>> {
    let page = pagination::page(query.limit, query.cursor.as_deref())?;
    let rows = time
        .list_for_task(Viewer::of(&caller.session), task_id, page)
        .await?;
    Ok(Json(Paginated::from_rows(rows, page, |entry| entry.id)))
}

/// Logs a finished entry on the task, e.g. time spent before it was tracked.
/// Anyone who can see the task may log time on it.
#[utoipa::path(
    post, path = paths::tracking::TASK_ENTRIES, tag = "time",
    params(("id" = Uuid, Path, description = "Task id")),
    request_body = ManualEntryRequest,
    responses(
        (status = 201, body = TimeEntryResponse), (status = 401), (status = 404),
        (status = 409, description = "The task, group or workspace is archived"),
        (status = 422),
    )
)]
pub async fn create_manual(
    State(time): State<TimeService>,
    caller: Reader,
    Path(task_id): Path<Uuid>,
    ApiJson(body): ApiJson<ManualEntryRequest>,
) -> AppResult<(StatusCode, Json<TimeEntryResponse>)> {
    let (span, note) = body.into_parts()?;
    let entry = time
        .log_manual(Viewer::of(&caller.session), task_id, span, note.as_deref())
        .await?;
    Ok((StatusCode::CREATED, Json(entry.into())))
}

/// Changes an entry's start, end or note. The owner or a manager may (`403`
/// otherwise).
#[utoipa::path(
    patch, path = paths::tracking::ENTRY, tag = "time",
    params(("id" = Uuid, Path, description = "Time entry id")),
    request_body = UpdateEntryRequest,
    responses(
        (status = 200, body = TimeEntryResponse), (status = 401), (status = 403),
        (status = 404), (status = 409, description = "The task, group or workspace is archived"),
        (status = 422, description = "The end is not after the start"),
    )
)]
pub async fn update(
    State(time): State<TimeService>,
    caller: Reader,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<UpdateEntryRequest>,
) -> AppResult<Json<TimeEntryResponse>> {
    let entry = time
        .update(editor(&caller), id, body.into_changes()?)
        .await?;
    Ok(Json(entry.into()))
}

/// Deletes a time entry for good. The owner or a manager may (`403` otherwise).
#[utoipa::path(
    delete, path = paths::tracking::ENTRY, tag = "time",
    params(("id" = Uuid, Path, description = "Time entry id")),
    responses(
        (status = 204), (status = 401), (status = 403), (status = 404),
        (status = 409, description = "The task, group or workspace is archived"),
    )
)]
pub async fn delete(
    State(time): State<TimeService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    time.delete(editor(&caller), id).await?;
    Ok(StatusCode::NO_CONTENT)
}
