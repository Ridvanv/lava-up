//! A task's checklists: listing, adding, renaming, ordering and deleting.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::{Editor, Reader, complete_list};
use crate::{
    error::AppResult,
    http::{extract::ApiJson, paths},
    pagination::Paginated,
    tasks::{
        checklists::{
            dto::{ChecklistNameRequest, ChecklistResponse, ReorderChecklistsRequest},
            service::ChecklistService,
        },
        service::TaskEditor,
    },
    workspaces::model::Viewer,
};

/// A task's checklists with their items, in order (all of them; at most 20,
/// so `next_cursor` is always `null`).
#[utoipa::path(
    get, path = paths::checklists::TASK_CHECKLISTS, tag = "checklists",
    params(("id" = Uuid, Path, description = "Task id")),
    responses((status = 200, body = Paginated<ChecklistResponse>), (status = 404))
)]
pub async fn list(
    State(checklists): State<ChecklistService>,
    caller: Reader,
    Path(task_id): Path<Uuid>,
) -> AppResult<Json<Paginated<ChecklistResponse>>> {
    let rows = checklists
        .list(Viewer::of(&caller.session), task_id)
        .await?;
    Ok(Json(complete_list(rows)))
}

/// Add a checklist at the end of the task's checklists. Allowed to whoever
/// may edit the task.
#[utoipa::path(
    post, path = paths::checklists::TASK_CHECKLISTS, tag = "checklists",
    params(("id" = Uuid, Path, description = "Task id")),
    request_body = ChecklistNameRequest,
    responses(
        (status = 201, body = ChecklistResponse), (status = 403), (status = 404),
        (status = 409, description = "20 checklists reached, or the task, group or workspace is archived"),
        (status = 422),
    )
)]
pub async fn create(
    State(checklists): State<ChecklistService>,
    caller: Editor,
    Path(task_id): Path<Uuid>,
    ApiJson(body): ApiJson<ChecklistNameRequest>,
) -> AppResult<(StatusCode, Json<ChecklistResponse>)> {
    let editor = TaskEditor::of(&caller.session);
    let checklist = checklists
        .create(editor, task_id, body.into_name()?)
        .await?;
    Ok((StatusCode::CREATED, Json(checklist.into())))
}

/// Put the task's checklists in a new order.
#[utoipa::path(
    put, path = paths::checklists::TASK_CHECKLIST_ORDER, tag = "checklists",
    params(("id" = Uuid, Path, description = "Task id")),
    request_body = ReorderChecklistsRequest,
    responses(
        (status = 200, body = Paginated<ChecklistResponse>), (status = 403), (status = 404),
        (status = 409), (status = 422, description = "Not every checklist listed exactly once"),
    )
)]
pub async fn reorder(
    State(checklists): State<ChecklistService>,
    caller: Editor,
    Path(task_id): Path<Uuid>,
    ApiJson(body): ApiJson<ReorderChecklistsRequest>,
) -> AppResult<Json<Paginated<ChecklistResponse>>> {
    let editor = TaskEditor::of(&caller.session);
    let rows = checklists
        .reorder(editor, task_id, &body.checklist_ids)
        .await?;
    Ok(Json(complete_list(rows)))
}

/// Rename a checklist.
#[utoipa::path(
    patch, path = paths::checklists::ITEM, tag = "checklists",
    params(("id" = Uuid, Path)),
    request_body = ChecklistNameRequest,
    responses(
        (status = 200, body = ChecklistResponse), (status = 403), (status = 404),
        (status = 409), (status = 422),
    )
)]
pub async fn rename(
    State(checklists): State<ChecklistService>,
    caller: Editor,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<ChecklistNameRequest>,
) -> AppResult<Json<ChecklistResponse>> {
    let editor = TaskEditor::of(&caller.session);
    let checklist = checklists.rename(editor, id, body.into_name()?).await?;
    Ok(Json(checklist.into()))
}

/// Delete a checklist with all its items.
#[utoipa::path(
    delete, path = paths::checklists::ITEM, tag = "checklists",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = 403), (status = 404), (status = 409))
)]
pub async fn delete(
    State(checklists): State<ChecklistService>,
    caller: Editor,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    checklists
        .delete(TaskEditor::of(&caller.session), id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
