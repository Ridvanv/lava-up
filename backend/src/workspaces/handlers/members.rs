//! Workspace members.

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
        extract::{ApiQuery, ClientInfo},
        paths,
    },
    pagination::{PageQuery, Paginated, page},
    workspaces::{dto::WorkspaceMemberResponse, service::WorkspaceService},
};

/// Members of a workspace the caller can see.
#[utoipa::path(
    get, path = paths::workspaces::MEMBERS, tag = "workspaces",
    params(("id" = Uuid, Path), PageQuery),
    responses(
        (status = 200, body = Paginated<WorkspaceMemberResponse>), (status = 401), (status = 404),
    )
)]
pub async fn list(
    State(workspaces): State<WorkspaceService>,
    caller: Reader,
    Path(id): Path<Uuid>,
    ApiQuery(query): ApiQuery<PageQuery>,
) -> AppResult<Json<Paginated<WorkspaceMemberResponse>>> {
    let page = page(query.limit, query.cursor.as_deref())?;
    let rows = workspaces.members(viewer(&caller), id, page).await?;
    Ok(Json(Paginated::from_rows(rows, page, |member| {
        member.user_id
    })))
}

/// Add a user to a workspace (no-op if already a member). Requires `workspaces.manage`.
#[utoipa::path(
    put, path = paths::workspaces::MEMBER, tag = "workspaces",
    params(("id" = Uuid, Path), ("user_id" = Uuid, Path)),
    responses(
        (status = 204), (status = 403), (status = 404),
        (status = 409, description = "Workspace archived, or user deactivated"),
    )
)]
pub async fn add(
    State(workspaces): State<WorkspaceService>,
    caller: Admin,
    client: ClientInfo,
    Path((id, user_id)): Path<(Uuid, Uuid)>,
) -> AppResult<StatusCode> {
    workspaces
        .add_member(context(&caller, &client), id, user_id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Remove a user from a workspace. Requires `workspaces.manage`.
#[utoipa::path(
    delete, path = paths::workspaces::MEMBER, tag = "workspaces",
    params(("id" = Uuid, Path), ("user_id" = Uuid, Path)),
    responses((status = 204), (status = 403), (status = 404))
)]
pub async fn remove(
    State(workspaces): State<WorkspaceService>,
    caller: Admin,
    client: ClientInfo,
    Path((id, user_id)): Path<(Uuid, Uuid)>,
) -> AppResult<StatusCode> {
    workspaces
        .remove_member(context(&caller, &client), id, user_id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
