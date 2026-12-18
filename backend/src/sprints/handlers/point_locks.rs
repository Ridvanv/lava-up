//! Hiding a sprint's story points from chosen people.

use axum::{
    Json,
    extract::{Path, State},
};
use uuid::Uuid;

use super::{Manager, Planner, Reader};
use crate::{
    error::AppResult,
    http::{extract::ApiJson, paths},
    live::NotificationService,
    sprints::{
        dto::{BacklogPointLockResponse, LockSprintPointsRequest, SprintResponse},
        service::SprintService,
    },
    workspaces::model::Viewer,
};

/// Hide the sprint's story points from the people named: the points column
/// still shows for them, its values do not. Sets a new lock, owned by the
/// caller, or changes the caller's own lock. Requires `sprints.manage`.
#[utoipa::path(
    put, path = paths::sprints::POINT_LOCK, tag = "sprints",
    params(("id" = Uuid, Path, description = "Sprint id")),
    request_body = LockSprintPointsRequest,
    responses(
        (status = 200, body = SprintResponse),
        (status = 403, description = "No `sprints.manage`, or someone else locked the points"),
        (status = 404),
        (status = 409, description = "The group is archived"),
        (status = 422, description = "No one besides the caller, too many people, or an unknown user"),
    )
)]
pub async fn lock_points(
    State(sprints): State<SprintService>,
    State(notifications): State<NotificationService>,
    caller: Manager,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<LockSprintPointsRequest>,
) -> AppResult<Json<SprintResponse>> {
    let sprint = sprints
        .lock_points(Viewer::of(&caller.session), id, body.hidden_from)
        .await?;
    notifications
        .sprint_updated(sprint.id, sprint.group_id)
        .await?;
    Ok(Json(sprint.into()))
}

/// Show the sprint's story points to everyone again. Only whoever locked
/// them can; a sprint without a lock is returned unchanged. Requires
/// `sprints.manage`.
#[utoipa::path(
    delete, path = paths::sprints::POINT_LOCK, tag = "sprints",
    params(("id" = Uuid, Path, description = "Sprint id")),
    responses(
        (status = 200, body = SprintResponse),
        (status = 403, description = "No `sprints.manage`, or someone else locked the points"),
        (status = 404),
        (status = 409, description = "The group is archived"),
    )
)]
pub async fn unlock_points(
    State(sprints): State<SprintService>,
    State(notifications): State<NotificationService>,
    caller: Manager,
    Path(id): Path<Uuid>,
) -> AppResult<Json<SprintResponse>> {
    let sprint = sprints
        .unlock_points(Viewer::of(&caller.session), id)
        .await?;
    notifications
        .sprint_updated(sprint.id, sprint.group_id)
        .await?;
    Ok(Json(sprint.into()))
}

/// The lock of a space's backlog: who its story points are hidden from, or
/// `null`. `404` if the caller cannot see the space.
#[utoipa::path(
    get, path = paths::sprints::BACKLOG_POINT_LOCK, tag = "sprints",
    params(("id" = Uuid, Path, description = "Workspace (space) id")),
    responses((status = 200, body = BacklogPointLockResponse), (status = 401), (status = 404))
)]
pub async fn backlog_lock(
    State(sprints): State<SprintService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> AppResult<Json<BacklogPointLockResponse>> {
    let lock = sprints
        .backlog_point_lock(Viewer::of(&caller.session), id)
        .await?;
    Ok(Json(lock.into()))
}

/// Hide the story points of the space's backlog (its tasks in no sprint)
/// from the people named. Sets a new lock, owned by the caller, or changes
/// the caller's own lock. Requires `backlog.manage`.
#[utoipa::path(
    put, path = paths::sprints::BACKLOG_POINT_LOCK, tag = "sprints",
    params(("id" = Uuid, Path, description = "Workspace (space) id")),
    request_body = LockSprintPointsRequest,
    responses(
        (status = 200, body = BacklogPointLockResponse),
        (status = 403, description = "No `backlog.manage`, or someone else locked the points"),
        (status = 404),
        (status = 409, description = "The space is archived"),
        (status = 422, description = "No one besides the caller, too many people, or an unknown user"),
    )
)]
pub async fn lock_backlog_points(
    State(sprints): State<SprintService>,
    caller: Planner,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<LockSprintPointsRequest>,
) -> AppResult<Json<BacklogPointLockResponse>> {
    let lock = sprints
        .lock_backlog_points(Viewer::of(&caller.session), id, body.hidden_from)
        .await?;
    Ok(Json(lock.into()))
}

/// Show the backlog's story points to everyone again. Only whoever locked
/// them can; without a lock nothing changes. Requires `backlog.manage`.
#[utoipa::path(
    delete, path = paths::sprints::BACKLOG_POINT_LOCK, tag = "sprints",
    params(("id" = Uuid, Path, description = "Workspace (space) id")),
    responses(
        (status = 200, body = BacklogPointLockResponse),
        (status = 403, description = "No `backlog.manage`, or someone else locked the points"),
        (status = 404),
        (status = 409, description = "The space is archived"),
    )
)]
pub async fn unlock_backlog_points(
    State(sprints): State<SprintService>,
    caller: Planner,
    Path(id): Path<Uuid>,
) -> AppResult<Json<BacklogPointLockResponse>> {
    sprints
        .unlock_backlog_points(Viewer::of(&caller.session), id)
        .await?;
    Ok(Json(BacklogPointLockResponse { point_lock: None }))
}
