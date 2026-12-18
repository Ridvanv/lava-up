//! A task's custom field values. Each change returns the task.

use axum::{
    Json,
    extract::{Path, State},
};
use uuid::Uuid;

use super::Editor;
use crate::{
    error::AppResult,
    http::{extract::ApiJson, paths},
    tasks::{
        dto::TaskResponse,
        fields::{dto::SetFieldValueRequest, service::FieldService},
        service::TaskEditor,
    },
};

/// Set a task's value of a field of its group. Allowed to whoever may edit
/// the task.
#[utoipa::path(
    put, path = paths::fields::TASK_VALUE, tag = "fields",
    params(("id" = Uuid, Path, description = "Task id"), ("field_id" = Uuid, Path)),
    request_body = SetFieldValueRequest,
    responses(
        (status = 200, body = TaskResponse), (status = 403),
        (status = 404, description = "No such task, or the field is not of its group"),
        (status = 409, description = "Field archived, user not a group member, or task, group or workspace archived"),
        (status = 422, description = "The value does not fit the field's kind"),
    )
)]
pub async fn set(
    State(fields): State<FieldService>,
    caller: Editor,
    Path((task_id, field_id)): Path<(Uuid, Uuid)>,
    ApiJson(body): ApiJson<SetFieldValueRequest>,
) -> AppResult<Json<TaskResponse>> {
    let editor = TaskEditor::of(&caller.session);
    let task = fields
        .set_value(editor, task_id, field_id, &body.value)
        .await?;
    Ok(Json(task.into()))
}

/// Clear a task's value of a field. Allowed to whoever may edit the task.
#[utoipa::path(
    delete, path = paths::fields::TASK_VALUE, tag = "fields",
    params(("id" = Uuid, Path, description = "Task id"), ("field_id" = Uuid, Path)),
    responses(
        (status = 200, body = TaskResponse), (status = 403),
        (status = 404, description = "No such task, or it has no value for the field"),
        (status = 409),
    )
)]
pub async fn clear(
    State(fields): State<FieldService>,
    caller: Editor,
    Path((task_id, field_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<TaskResponse>> {
    let editor = TaskEditor::of(&caller.session);
    let task = fields.clear_value(editor, task_id, field_id).await?;
    Ok(Json(task.into()))
}
