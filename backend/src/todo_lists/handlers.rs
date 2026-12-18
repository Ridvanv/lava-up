use super::dto::*;
use crate::{
    auth::{
        Authorized,
        require::{ManageTasks, ViewWork},
    },
    error::AppResult,
    http::{
        extract::{ApiJson, ClientInfo},
        paths,
    },
    state::AppState,
};
use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use uuid::Uuid;

#[utoipa::path(get, path = paths::todo_lists::WORKSPACE_TODO_LISTS, tag = "todo-lists", params(("id"=Uuid, Path), ListTodoListsQuery), responses((status=200, body=Vec<TodoListResponse>),(status=404)))]
pub async fn list(
    State(state): State<AppState>,
    caller: Authorized<ViewWork>,
    Path(workspace_id): Path<Uuid>,
    Query(q): Query<ListTodoListsQuery>,
) -> AppResult<Json<Vec<TodoListResponse>>> {
    Ok(Json(
        state
            .todo_lists
            .list(caller.viewer(), workspace_id, q.archived.unwrap_or(false))
            .await?
            .into_iter()
            .map(Into::into)
            .collect(),
    ))
}
#[utoipa::path(post, path = paths::todo_lists::WORKSPACE_TODO_LISTS, tag = "todo-lists", params(("id"=Uuid, Path)), request_body=CreateTodoListRequest, responses((status=201, body=TodoListResponse),(status=403),(status=404),(status=409)))]
pub async fn create(
    State(state): State<AppState>,
    caller: Authorized<ManageTasks>,
    client: ClientInfo,
    Path(workspace_id): Path<Uuid>,
    ApiJson(body): ApiJson<CreateTodoListRequest>,
) -> AppResult<(StatusCode, Json<TodoListResponse>)> {
    let ctx = crate::audit::AuditContext::user(caller.session.user.id, &client);
    Ok((
        StatusCode::CREATED,
        Json(
            state
                .todo_lists
                .create(
                    caller.viewer(),
                    ctx,
                    workspace_id,
                    body.name,
                    body.description,
                )
                .await?
                .into(),
        ),
    ))
}
#[utoipa::path(get, path = paths::todo_lists::TODO_LIST, tag = "todo-lists", params(("id"=Uuid, Path)), responses((status=200, body=TodoListResponse),(status=404)))]
pub async fn get(
    State(state): State<AppState>,
    caller: Authorized<ViewWork>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<TodoListResponse>> {
    Ok(Json(
        state.todo_lists.get(caller.viewer(), id).await?.into(),
    ))
}
#[utoipa::path(patch, path = paths::todo_lists::TODO_LIST, tag = "todo-lists", params(("id"=Uuid, Path)), request_body=UpdateTodoListRequest, responses((status=200, body=TodoListResponse),(status=403),(status=404),(status=409)))]
pub async fn update(
    State(state): State<AppState>,
    caller: Authorized<ManageTasks>,
    client: ClientInfo,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<UpdateTodoListRequest>,
) -> AppResult<Json<TodoListResponse>> {
    let ctx = crate::audit::AuditContext::user(caller.session.user.id, &client);
    Ok(Json(
        state
            .todo_lists
            .update(caller.viewer(), ctx, id, body.name, body.description)
            .await?
            .into(),
    ))
}
#[utoipa::path(post, path = paths::todo_lists::ARCHIVE, tag = "todo-lists", params(("id"=Uuid, Path)), responses((status=200, body=TodoListResponse),(status=403),(status=404)))]
pub async fn archive(
    State(state): State<AppState>,
    caller: Authorized<ManageTasks>,
    client: ClientInfo,
    Path(id): Path<Uuid>,
) -> AppResult<Json<TodoListResponse>> {
    let ctx = crate::audit::AuditContext::user(caller.session.user.id, &client);
    Ok(Json(
        state
            .todo_lists
            .set_archived(caller.viewer(), ctx, id, true)
            .await?
            .into(),
    ))
}
#[utoipa::path(post, path = paths::todo_lists::RESTORE, tag = "todo-lists", params(("id"=Uuid, Path)), responses((status=200, body=TodoListResponse),(status=403),(status=404)))]
pub async fn restore(
    State(state): State<AppState>,
    caller: Authorized<ManageTasks>,
    client: ClientInfo,
    Path(id): Path<Uuid>,
) -> AppResult<Json<TodoListResponse>> {
    let ctx = crate::audit::AuditContext::user(caller.session.user.id, &client);
    Ok(Json(
        state
            .todo_lists
            .set_archived(caller.viewer(), ctx, id, false)
            .await?
            .into(),
    ))
}
#[utoipa::path(get, path = paths::todo_lists::ITEMS, tag = "todo-lists", params(("id"=Uuid, Path)), responses((status=200, body=Vec<TodoItemResponse>),(status=404)))]
pub async fn list_items(
    State(state): State<AppState>,
    caller: Authorized<ViewWork>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Vec<TodoItemResponse>>> {
    Ok(Json(
        state
            .todo_lists
            .list_items(caller.viewer(), id)
            .await?
            .into_iter()
            .map(Into::into)
            .collect(),
    ))
}
#[utoipa::path(post, path = paths::todo_lists::ITEMS, tag = "todo-lists", params(("id"=Uuid, Path)), request_body=CreateTodoItemRequest, responses((status=201, body=TodoItemResponse),(status=403),(status=404),(status=409)))]
pub async fn create_item(
    State(state): State<AppState>,
    caller: Authorized<ManageTasks>,
    client: ClientInfo,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<CreateTodoItemRequest>,
) -> AppResult<(StatusCode, Json<TodoItemResponse>)> {
    let ctx = crate::audit::AuditContext::user(caller.session.user.id, &client);
    Ok((
        StatusCode::CREATED,
        Json(
            state
                .todo_lists
                .create_item(caller.viewer(), ctx, id, body.text)
                .await?
                .into(),
        ),
    ))
}
#[utoipa::path(patch, path = paths::todo_lists::ITEM, tag = "todo-lists", params(("id"=Uuid, Path)), request_body=UpdateTodoItemRequest, responses((status=200, body=TodoItemResponse),(status=403),(status=404),(status=409)))]
pub async fn update_item(
    State(state): State<AppState>,
    caller: Authorized<ManageTasks>,
    client: ClientInfo,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<UpdateTodoItemRequest>,
) -> AppResult<Json<TodoItemResponse>> {
    let ctx = crate::audit::AuditContext::user(caller.session.user.id, &client);
    Ok(Json(
        state
            .todo_lists
            .update_item(caller.viewer(), ctx, id, body.text, body.done)
            .await?
            .into(),
    ))
}
#[utoipa::path(delete, path = paths::todo_lists::ITEM, tag = "todo-lists", params(("id"=Uuid, Path)), responses((status=204),(status=403),(status=404)))]
pub async fn delete_item(
    State(state): State<AppState>,
    caller: Authorized<ManageTasks>,
    client: ClientInfo,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    let ctx = crate::audit::AuditContext::user(caller.session.user.id, &client);
    state
        .todo_lists
        .delete_item(caller.viewer(), ctx, id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
