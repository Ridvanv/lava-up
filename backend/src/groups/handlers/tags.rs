//! Tags on a group.

use axum::{
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::{Manager, manager};
use crate::{
    error::AppResult,
    groups::service::GroupService,
    http::{extract::ClientInfo, paths},
};

/// Put a tag of the group's workspace on the group (no-op if already there).
/// Requires `groups.manage`.
#[utoipa::path(
    put, path = paths::groups::TAG, tag = "tags",
    params(("id" = Uuid, Path, description = "Group id"), ("tag_id" = Uuid, Path)),
    responses(
        (status = 204), (status = 403),
        (status = 404, description = "No such group, or the tag is not in its workspace's list"),
        (status = 409, description = "20 tags reached, or the group or workspace is archived"),
    )
)]
pub async fn add(
    State(groups): State<GroupService>,
    caller: Manager,
    client: ClientInfo,
    Path((id, tag_id)): Path<(Uuid, Uuid)>,
) -> AppResult<StatusCode> {
    let (viewer, _) = manager(&caller, &client);
    groups.add_tag(viewer, id, tag_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Take a tag off the group. Requires `groups.manage`.
#[utoipa::path(
    delete, path = paths::groups::TAG, tag = "tags",
    params(("id" = Uuid, Path, description = "Group id"), ("tag_id" = Uuid, Path)),
    responses(
        (status = 204), (status = 403), (status = 404),
        (status = 409, description = "The group or its workspace is archived"),
    )
)]
pub async fn remove(
    State(groups): State<GroupService>,
    caller: Manager,
    client: ClientInfo,
    Path((id, tag_id)): Path<(Uuid, Uuid)>,
) -> AppResult<StatusCode> {
    let (viewer, _) = manager(&caller, &client);
    groups.remove_tag(viewer, id, tag_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
