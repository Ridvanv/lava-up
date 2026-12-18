//! Checklist items. Each change returns the whole checklist.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::Editor;
use crate::{
    error::AppResult,
    http::{extract::ApiJson, paths},
    live::NotificationService,
    tasks::{
        checklists::{
            dto::{ChecklistResponse, CreateItemRequest, ReorderItemsRequest, UpdateItemRequest},
            service::ChecklistService,
        },
        service::TaskEditor,
    },
};

/// Add an item (optionally nested under a top-level item). Allowed to
/// whoever may edit the task.
#[utoipa::path(
    post, path = paths::checklists::ITEMS, tag = "checklists",
    params(("id" = Uuid, Path, description = "Checklist id")),
    request_body = CreateItemRequest,
    responses(
        (status = 201, body = ChecklistResponse), (status = 403), (status = 404),
        (status = 409, description = "200 items reached, assignee not a group member, or archived"),
        (status = 422, description = "Invalid text, or the parent is not a top-level item of this checklist"),
    )
)]
pub async fn create(
    State(checklists): State<ChecklistService>,
    State(notifications): State<NotificationService>,
    caller: Editor,
    Path(checklist_id): Path<Uuid>,
    ApiJson(body): ApiJson<CreateItemRequest>,
) -> AppResult<(StatusCode, Json<ChecklistResponse>)> {
    let assigned_to = body.assignee_id;
    let editor = TaskEditor::of(&caller.session);
    let checklist = checklists
        .add_item(editor, checklist_id, body.into_command()?)
        .await?;
    if let Some(user_id) = assigned_to
        && user_id != caller.session.user.id
        && let Some(item) = checklist
            .items
            .iter()
            .rev()
            .find(|item| item.assignee_id == Some(user_id))
    {
        notifications
            .checklist_item_assigned(
                item.task_id,
                item.id,
                user_id,
                caller.session.user.id,
                &item.text,
            )
            .await?;
    }
    Ok((StatusCode::CREATED, Json(checklist.into())))
}

/// Edit or tick off an item. Whoever may edit the task may change anything;
/// the item's assignee may change its text and `done`, but not reassign it.
#[utoipa::path(
    patch, path = paths::checklists::CHECKLIST_ITEM, tag = "checklists",
    params(("id" = Uuid, Path)),
    request_body = UpdateItemRequest,
    responses(
        (status = 200, body = ChecklistResponse), (status = 403), (status = 404),
        (status = 409, description = "Assignee not a group member, or archived"),
        (status = 422),
    )
)]
pub async fn update(
    State(checklists): State<ChecklistService>,
    State(notifications): State<NotificationService>,
    caller: Editor,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<UpdateItemRequest>,
) -> AppResult<Json<ChecklistResponse>> {
    let assigned_to = body.assignee_id.flatten();
    let editor = TaskEditor::of(&caller.session);
    let checklist = checklists
        .update_item(editor, id, body.into_command()?)
        .await?;
    if let Some(user_id) = assigned_to
        && user_id != caller.session.user.id
        && let Some(item) = checklist.items.iter().find(|item| item.id == id)
    {
        notifications
            .checklist_item_assigned(
                item.task_id,
                item.id,
                user_id,
                caller.session.user.id,
                &item.text,
            )
            .await?;
    }
    Ok(Json(checklist.into()))
}

/// Delete an item with its nested items.
#[utoipa::path(
    delete, path = paths::checklists::CHECKLIST_ITEM, tag = "checklists",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ChecklistResponse), (status = 403), (status = 404),
        (status = 409),
    )
)]
pub async fn delete(
    State(checklists): State<ChecklistService>,
    caller: Editor,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ChecklistResponse>> {
    let checklist = checklists
        .delete_item(TaskEditor::of(&caller.session), id)
        .await?;
    Ok(Json(checklist.into()))
}

/// Order the items with one parent (the top-level items, or one item's
/// nested items).
#[utoipa::path(
    put, path = paths::checklists::ITEM_ORDER, tag = "checklists",
    params(("id" = Uuid, Path, description = "Checklist id")),
    request_body = ReorderItemsRequest,
    responses(
        (status = 200, body = ChecklistResponse), (status = 403), (status = 404),
        (status = 409), (status = 422, description = "Not every sibling listed exactly once"),
    )
)]
pub async fn reorder(
    State(checklists): State<ChecklistService>,
    caller: Editor,
    Path(checklist_id): Path<Uuid>,
    ApiJson(body): ApiJson<ReorderItemsRequest>,
) -> AppResult<Json<ChecklistResponse>> {
    let editor = TaskEditor::of(&caller.session);
    let checklist = checklists
        .reorder_items(editor, checklist_id, body.parent_item_id, &body.item_ids)
        .await?;
    Ok(Json(checklist.into()))
}
