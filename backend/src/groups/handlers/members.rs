//! Group members.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::{Manager, Reader, manager, reader};
use crate::{
    error::AppResult,
    groups::{dto::GroupMemberResponse, service::GroupService},
    http::{
        extract::{ApiQuery, ClientInfo},
        paths,
    },
    pagination::{PageQuery, Paginated, page},
};

/// Members of a group the caller can see.
#[utoipa::path(
    get, path = paths::groups::MEMBERS, tag = "groups",
    params(("id" = Uuid, Path), PageQuery),
    responses(
        (status = 200, body = Paginated<GroupMemberResponse>), (status = 401), (status = 404),
        (status = 422),
    )
)]
pub async fn list(
    State(groups): State<GroupService>,
    caller: Reader,
    Path(id): Path<Uuid>,
    ApiQuery(query): ApiQuery<PageQuery>,
) -> AppResult<Json<Paginated<GroupMemberResponse>>> {
    let page = page(query.limit, query.cursor.as_deref())?;
    let rows = groups.members(reader(&caller), id, page).await?;
    Ok(Json(Paginated::from_rows(rows, page, |member| {
        member.user_id
    })))
}

/// Add a member of the group's workspace (no-op if already a member).
/// Requires `groups.manage`.
#[utoipa::path(
    put, path = paths::groups::MEMBER, tag = "groups",
    params(("id" = Uuid, Path), ("user_id" = Uuid, Path)),
    responses(
        (status = 204), (status = 403), (status = 404),
        (status = 409, description = "Group or workspace archived, user deactivated, or not a workspace member"),
    )
)]
pub async fn add(
    State(groups): State<GroupService>,
    caller: Manager,
    client: ClientInfo,
    Path((id, user_id)): Path<(Uuid, Uuid)>,
) -> AppResult<StatusCode> {
    let (viewer, context) = manager(&caller, &client);
    groups.add_member(viewer, context, id, user_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Remove a member from a group. Someone a team on the group holds stays in through that team
/// (only their direct add goes). Requires `groups.manage`.
#[utoipa::path(
    delete, path = paths::groups::MEMBER, tag = "groups",
    params(("id" = Uuid, Path), ("user_id" = Uuid, Path)),
    responses(
        (status = 204), (status = 403), (status = 404),
        (status = 409, description = "Group or workspace archived, or only in through a team"),
    )
)]
pub async fn remove(
    State(groups): State<GroupService>,
    caller: Manager,
    client: ClientInfo,
    Path((id, user_id)): Path<(Uuid, Uuid)>,
) -> AppResult<StatusCode> {
    let (viewer, context) = manager(&caller, &client);
    groups.remove_member(viewer, context, id, user_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
