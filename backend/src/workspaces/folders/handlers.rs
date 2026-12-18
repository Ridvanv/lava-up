use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::{
    dto::{CreateFolderRequest, FolderResponse, UpdateFolderRequest},
    hierarchy::WorkspaceHierarchyResponse,
};
use crate::{
    auth::{
        Authorized,
        require::{ManageGroups, ViewWork},
    },
    error::AppResult,
    http::{
        extract::{ApiJson, ClientInfo},
        paths,
    },
    state::AppState,
};

type Manager = Authorized<ManageGroups>;

#[utoipa::path(post, path = paths::workspaces::FOLDERS, tag = "workspaces",
    params(("id" = Uuid, Path)), request_body = CreateFolderRequest,
    responses((status=201, body=FolderResponse),(status=403),(status=404),(status=409)))]
pub async fn create(
    State(state): State<AppState>,
    caller: Manager,
    client: ClientInfo,
    Path(workspace_id): Path<Uuid>,
    ApiJson(body): ApiJson<CreateFolderRequest>,
) -> AppResult<(StatusCode, Json<FolderResponse>)> {
    let ctx = crate::audit::AuditContext::user(caller.session.user.id, &client);
    let folder = state
        .folders
        .create(caller.viewer(), ctx, workspace_id, body.into_command()?)
        .await?;
    Ok((StatusCode::CREATED, Json(folder.into())))
}

#[utoipa::path(get, path = paths::workspaces::FOLDERS, tag = "workspaces",
    params(("id" = Uuid, Path), ("archived" = Option<bool>, Query)),
    responses((status=200, body=Vec<FolderResponse>),(status=404)))]
pub async fn list(
    State(state): State<AppState>,
    caller: Authorized<ViewWork>,
    Path(workspace_id): Path<Uuid>,
    axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> AppResult<Json<Vec<FolderResponse>>> {
    let archived = q.get("archived").is_some_and(|v| v == "true");
    let rows = state
        .folders
        .list(caller.viewer(), workspace_id, archived)
        .await?;
    Ok(Json(rows.into_iter().map(Into::into).collect()))
}

#[utoipa::path(patch, path = paths::workspaces::FOLDER, tag = "workspaces",
    params(("id" = Uuid, Path)), request_body = UpdateFolderRequest,
    responses((status=200, body=FolderResponse),(status=403),(status=404),(status=409)))]
pub async fn update(
    State(state): State<AppState>,
    caller: Manager,
    client: ClientInfo,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<UpdateFolderRequest>,
) -> AppResult<Json<FolderResponse>> {
    let ctx = crate::audit::AuditContext::user(caller.session.user.id, &client);
    Ok(Json(
        state
            .folders
            .update(caller.viewer(), ctx, id, body.into_command()?)
            .await?
            .into(),
    ))
}

#[utoipa::path(post, path = paths::workspaces::FOLDER_ARCHIVE, tag = "workspaces",
    params(("id" = Uuid, Path)), responses((status=200, body=FolderResponse),(status=403),(status=404),(status=409)))]
pub async fn archive(
    State(state): State<AppState>,
    caller: Manager,
    client: ClientInfo,
    Path(id): Path<Uuid>,
) -> AppResult<Json<FolderResponse>> {
    let ctx = crate::audit::AuditContext::user(caller.session.user.id, &client);
    Ok(Json(
        state
            .folders
            .set_archived(caller.viewer(), ctx, id, true)
            .await?
            .into(),
    ))
}

#[utoipa::path(post, path = paths::workspaces::FOLDER_RESTORE, tag = "workspaces",
    params(("id" = Uuid, Path)), responses((status=200, body=FolderResponse),(status=403),(status=404),(status=409)))]
pub async fn restore(
    State(state): State<AppState>,
    caller: Manager,
    client: ClientInfo,
    Path(id): Path<Uuid>,
) -> AppResult<Json<FolderResponse>> {
    let ctx = crate::audit::AuditContext::user(caller.session.user.id, &client);
    Ok(Json(
        state
            .folders
            .set_archived(caller.viewer(), ctx, id, false)
            .await?
            .into(),
    ))
}

#[utoipa::path(get, path = paths::workspaces::HIERARCHY, tag = "workspaces",
    params(("id" = Uuid, Path)), responses((status=200, body=WorkspaceHierarchyResponse),(status=404)))]
pub async fn hierarchy(
    State(state): State<AppState>,
    caller: Authorized<ViewWork>,
    Path(workspace_id): Path<Uuid>,
) -> AppResult<Json<WorkspaceHierarchyResponse>> {
    Ok(Json(
        super::hierarchy_service::get_hierarchy(&state.db, caller.viewer(), workspace_id).await?,
    ))
}
