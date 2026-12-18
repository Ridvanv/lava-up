//! Listing, viewing and managing workspaces.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::{Admin, Reader, context, viewer};
use crate::{
    error::AppResult,
    http::{
        extract::{ApiJson, ApiQuery, ClientInfo},
        paths,
    },
    pagination::{Paginated, page},
    workspaces::{
        dto::{
            CreateWorkspaceRequest, ListWorkspacesQuery, UpdateWorkspaceRequest, WorkspaceResponse,
        },
        service::WorkspaceService,
    },
};

/// Workspaces the caller can see: their own; admins see all.
#[utoipa::path(
    get, path = paths::workspaces::COLLECTION, tag = "workspaces",
    params(ListWorkspacesQuery),
    responses((status = 200, body = Paginated<WorkspaceResponse>), (status = 401), (status = 422))
)]
pub async fn list(
    State(workspaces): State<WorkspaceService>,
    caller: Reader,
    ApiQuery(query): ApiQuery<ListWorkspacesQuery>,
) -> AppResult<Json<Paginated<WorkspaceResponse>>> {
    let page = page(query.limit, query.cursor.as_deref())?;
    let archived = query.archived.unwrap_or(false);
    let rows = workspaces.list(viewer(&caller), archived, page).await?;
    Ok(Json(Paginated::from_rows(rows, page, |workspace| {
        workspace.id
    })))
}

/// Create a workspace. Requires `workspaces.manage`.
#[utoipa::path(
    post, path = paths::workspaces::COLLECTION, tag = "workspaces",
    request_body = CreateWorkspaceRequest,
    responses(
        (status = 201, body = WorkspaceResponse), (status = 403),
        (status = 409, description = "Name already in use"), (status = 422),
    )
)]
pub async fn create(
    State(workspaces): State<WorkspaceService>,
    caller: Admin,
    client: ClientInfo,
    ApiJson(body): ApiJson<CreateWorkspaceRequest>,
) -> AppResult<(StatusCode, Json<WorkspaceResponse>)> {
    let workspace = workspaces
        .create(context(&caller, &client), body.into_command()?)
        .await?;
    Ok((StatusCode::CREATED, Json(workspace.into())))
}

/// One workspace. `404` if it does not exist or the caller is not a member.
#[utoipa::path(
    get, path = paths::workspaces::ITEM, tag = "workspaces",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = WorkspaceResponse), (status = 401), (status = 404))
)]
pub async fn get(
    State(workspaces): State<WorkspaceService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> AppResult<Json<WorkspaceResponse>> {
    Ok(Json(workspaces.get(viewer(&caller), id).await?.into()))
}

/// Rename a workspace or change its description. Requires `workspaces.manage`.
#[utoipa::path(
    patch, path = paths::workspaces::ITEM, tag = "workspaces",
    params(("id" = Uuid, Path)),
    request_body = UpdateWorkspaceRequest,
    responses(
        (status = 200, body = WorkspaceResponse), (status = 403), (status = 404),
        (status = 409, description = "Name in use, or the workspace is archived"), (status = 422),
    )
)]
pub async fn update(
    State(workspaces): State<WorkspaceService>,
    caller: Admin,
    client: ClientInfo,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<UpdateWorkspaceRequest>,
) -> AppResult<Json<WorkspaceResponse>> {
    let workspace = workspaces
        .update(context(&caller, &client), id, body.into_command()?)
        .await?;
    Ok(Json(workspace.into()))
}

/// Archive a workspace (hidden from members). Requires `workspaces.manage`.
#[utoipa::path(
    post, path = paths::workspaces::ARCHIVE, tag = "workspaces",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = WorkspaceResponse), (status = 403), (status = 404))
)]
pub async fn archive(
    State(workspaces): State<WorkspaceService>,
    caller: Admin,
    client: ClientInfo,
    Path(id): Path<Uuid>,
) -> AppResult<Json<WorkspaceResponse>> {
    let workspace = workspaces.archive(context(&caller, &client), id).await?;
    Ok(Json(workspace.into()))
}

/// Restore an archived workspace. Requires `workspaces.manage`.
#[utoipa::path(
    post, path = paths::workspaces::RESTORE, tag = "workspaces",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = WorkspaceResponse), (status = 403), (status = 404),
        (status = 409, description = "Name taken by another workspace"),
    )
)]
pub async fn restore(
    State(workspaces): State<WorkspaceService>,
    caller: Admin,
    client: ClientInfo,
    Path(id): Path<Uuid>,
) -> AppResult<Json<WorkspaceResponse>> {
    let workspace = workspaces.restore(context(&caller, &client), id).await?;
    Ok(Json(workspace.into()))
}
