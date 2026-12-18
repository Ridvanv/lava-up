//! Tags on the workspace itself. (`/workspaces/{id}/tags` is the workspace's
//! tag list; `/workspaces/{id}/applied-tags` are the tags it carries.)

use axum::{
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::Admin;
use crate::{
    error::AppResult,
    http::paths,
    workspaces::{model::Viewer, tags::service::TagService},
};

/// Put one of the workspace's tags on the workspace (no-op if already there).
/// Requires `workspaces.manage`.
#[utoipa::path(
    put, path = paths::workspaces::APPLIED_TAG, tag = "tags",
    params(("id" = Uuid, Path, description = "Workspace id"), ("tag_id" = Uuid, Path)),
    responses(
        (status = 204), (status = 403),
        (status = 404, description = "No such workspace, or the tag is not in its list"),
        (status = 409, description = "20 tags reached, or the workspace is archived"),
    )
)]
pub async fn add(
    State(tags): State<TagService>,
    caller: Admin,
    Path((workspace_id, tag_id)): Path<(Uuid, Uuid)>,
) -> AppResult<StatusCode> {
    tags.tag_workspace(Viewer::of(&caller.session), workspace_id, tag_id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Take a tag off the workspace (the tag stays in the list). Requires
/// `workspaces.manage`.
#[utoipa::path(
    delete, path = paths::workspaces::APPLIED_TAG, tag = "tags",
    params(("id" = Uuid, Path, description = "Workspace id"), ("tag_id" = Uuid, Path)),
    responses(
        (status = 204), (status = 403), (status = 404),
        (status = 409, description = "The workspace is archived"),
    )
)]
pub async fn remove(
    State(tags): State<TagService>,
    caller: Admin,
    Path((workspace_id, tag_id)): Path<(Uuid, Uuid)>,
) -> AppResult<StatusCode> {
    tags.untag_workspace(Viewer::of(&caller.session), workspace_id, tag_id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
