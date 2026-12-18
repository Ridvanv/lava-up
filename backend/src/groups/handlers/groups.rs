//! The group overview of a workspace, group details, and managing groups.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::{Manager, Reader, manager, reader};
use crate::{
    error::AppResult,
    groups::{
        dto::{CreateGroupRequest, GroupResponse, ListGroupsQuery, UpdateGroupRequest},
        service::GroupService,
    },
    http::{
        extract::{ApiJson, ApiQuery, ClientInfo},
        paths,
    },
    pagination::{Paginated, page},
};

/// Group overview of a workspace: the groups the caller belongs to (admins:
/// all), with member counts. `404` if the caller cannot see the workspace.
#[utoipa::path(
    get, path = paths::groups::WORKSPACE_GROUPS, tag = "groups",
    params(("id" = Uuid, Path, description = "Workspace id"), ListGroupsQuery),
    responses(
        (status = 200, body = Paginated<GroupResponse>), (status = 401), (status = 404),
        (status = 422),
    )
)]
pub async fn list(
    State(groups): State<GroupService>,
    caller: Reader,
    Path(workspace_id): Path<Uuid>,
    ApiQuery(query): ApiQuery<ListGroupsQuery>,
) -> AppResult<Json<Paginated<GroupResponse>>> {
    let page = page(query.limit, query.cursor.as_deref())?;
    let archived = query.archived.unwrap_or(false);
    let rows = groups
        .list(reader(&caller), workspace_id, archived, query.tag_id, page)
        .await?;
    Ok(Json(Paginated::from_rows(rows, page, |group| group.id)))
}

/// Create a group in a workspace the caller belongs to. Requires
/// `groups.manage`. A creator who is not an admin becomes its first member.
#[utoipa::path(
    post, path = paths::groups::WORKSPACE_GROUPS, tag = "groups",
    params(("id" = Uuid, Path, description = "Workspace id")),
    request_body = CreateGroupRequest,
    responses(
        (status = 201, body = GroupResponse), (status = 403), (status = 404),
        (status = 409, description = "Name already in use, or the workspace is archived"),
        (status = 422),
    )
)]
pub async fn create(
    State(groups): State<GroupService>,
    caller: Manager,
    client: ClientInfo,
    Path(workspace_id): Path<Uuid>,
    ApiJson(body): ApiJson<CreateGroupRequest>,
) -> AppResult<(StatusCode, Json<GroupResponse>)> {
    let (viewer, context) = manager(&caller, &client);
    let group = groups
        .create(viewer, context, workspace_id, body.into_command()?)
        .await?;
    Ok((StatusCode::CREATED, Json(group.into())))
}

/// Group details. `404` if it does not exist or the caller is not a member.
#[utoipa::path(
    get, path = paths::groups::ITEM, tag = "groups",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = GroupResponse), (status = 401), (status = 404))
)]
pub async fn get(
    State(groups): State<GroupService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> AppResult<Json<GroupResponse>> {
    Ok(Json(groups.get(reader(&caller), id).await?.into()))
}

/// Rename a group or change its description. Requires `groups.manage`.
#[utoipa::path(
    patch, path = paths::groups::ITEM, tag = "groups",
    params(("id" = Uuid, Path)),
    request_body = UpdateGroupRequest,
    responses(
        (status = 200, body = GroupResponse), (status = 403), (status = 404),
        (status = 409, description = "Name in use, or the group or its workspace is archived"),
        (status = 422),
    )
)]
pub async fn update(
    State(groups): State<GroupService>,
    caller: Manager,
    client: ClientInfo,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<UpdateGroupRequest>,
) -> AppResult<Json<GroupResponse>> {
    let (viewer, context) = manager(&caller, &client);
    let group = groups
        .update(viewer, context, id, body.into_command()?)
        .await?;
    Ok(Json(group.into()))
}

/// Archive a group (hidden from its members). Requires `groups.manage`.
#[utoipa::path(
    post, path = paths::groups::ARCHIVE, tag = "groups",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = GroupResponse), (status = 403), (status = 404),
        (status = 409, description = "The workspace is archived"),
    )
)]
pub async fn archive(
    State(groups): State<GroupService>,
    caller: Manager,
    client: ClientInfo,
    Path(id): Path<Uuid>,
) -> AppResult<Json<GroupResponse>> {
    let (viewer, context) = manager(&caller, &client);
    Ok(Json(groups.archive(viewer, context, id).await?.into()))
}

/// Restore an archived group. Requires `groups.manage`; archived groups are
/// only visible to admins.
#[utoipa::path(
    post, path = paths::groups::RESTORE, tag = "groups",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = GroupResponse), (status = 403), (status = 404),
        (status = 409, description = "Name taken by another group, or the workspace is archived"),
    )
)]
pub async fn restore(
    State(groups): State<GroupService>,
    caller: Manager,
    client: ClientInfo,
    Path(id): Path<Uuid>,
) -> AppResult<Json<GroupResponse>> {
    let (viewer, context) = manager(&caller, &client);
    Ok(Json(groups.restore(viewer, context, id).await?.into()))
}
