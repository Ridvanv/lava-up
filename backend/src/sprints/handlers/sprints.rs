//! Listing, creating, reading and editing sprints.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use sqlx::PgPool;
use uuid::Uuid;

use super::{Manager, Reader};
use crate::{
    error::AppResult,
    http::{
        extract::{ApiJson, ApiQuery},
        paths,
    },
    pagination::Paginated,
    sprints::{
        dto::{CreateSprintRequest, ListSprintsQuery, SprintResponse, UpdateSprintRequest},
        service::SprintService,
    },
    workspaces::{model::Viewer, planning},
};

/// A group's sprints in creation order, optionally only one status.
/// `404` if the caller cannot see the group.
#[utoipa::path(
    get, path = paths::sprints::GROUP_SPRINTS, tag = "sprints",
    params(("id" = Uuid, Path, description = "Group id"), ListSprintsQuery),
    responses(
        (status = 200, body = Paginated<SprintResponse>), (status = 401), (status = 404),
        (status = 422, description = "Invalid limit or cursor"),
    )
)]
pub async fn list(
    State(sprints): State<SprintService>,
    caller: Reader,
    Path(group_id): Path<Uuid>,
    ApiQuery(query): ApiQuery<ListSprintsQuery>,
) -> AppResult<Json<Paginated<SprintResponse>>> {
    let (status, page) = query.into_parts()?;
    let rows = sprints
        .list(Viewer::of(&caller.session), group_id, status, page)
        .await?;
    Ok(Json(Paginated::from_rows(rows, page, |sprint| sprint.id)))
}

/// Plan a sprint in a group. Requires `sprints.manage`.
#[utoipa::path(
    post, path = paths::sprints::GROUP_SPRINTS, tag = "sprints",
    params(("id" = Uuid, Path, description = "Group id")),
    request_body = CreateSprintRequest,
    responses(
        (status = 201, body = SprintResponse), (status = 403), (status = 404),
        (status = 409, description = "Name in use, or the group or its workspace is archived"),
        (status = 422, description = "Invalid fields, dates out of order, or the lead is not an active group member"),
    )
)]
pub async fn create(
    State(db): State<PgPool>,
    State(sprints): State<SprintService>,
    caller: Manager,
    Path(group_id): Path<Uuid>,
    ApiJson(body): ApiJson<CreateSprintRequest>,
) -> AppResult<(StatusCode, Json<SprintResponse>)> {
    let viewer = Viewer::of(&caller.session);
    let sprint = sprints
        .create(viewer, group_id, body.into_command()?)
        .await?;
    // The sprint shows up in the team planning; it exists either way.
    if let Err(error) = planning::service::adopt_sprints(&db, Some(viewer.user_id)).await {
        tracing::warn!(?error, sprint_id = %sprint.id, "could not add the sprint to the planning");
    }
    Ok((StatusCode::CREATED, Json(sprint.into())))
}

/// One sprint. `404` if it does not exist or the caller cannot see its group.
#[utoipa::path(
    get, path = paths::sprints::ITEM, tag = "sprints",
    params(("id" = Uuid, Path, description = "Sprint id")),
    responses((status = 200, body = SprintResponse), (status = 401), (status = 404))
)]
pub async fn get(
    State(sprints): State<SprintService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> AppResult<Json<SprintResponse>> {
    let sprint = sprints.get(Viewer::of(&caller.session), id).await?;
    Ok(Json(sprint.into()))
}

/// Edit a planned or active sprint. Requires `sprints.manage`.
#[utoipa::path(
    patch, path = paths::sprints::ITEM, tag = "sprints",
    params(("id" = Uuid, Path, description = "Sprint id")),
    request_body = UpdateSprintRequest,
    responses(
        (status = 200, body = SprintResponse), (status = 403), (status = 404),
        (status = 409, description = "Name in use, the sprint is completed, or the group is archived"),
        (status = 422, description = "Invalid fields, dates out of order, or the lead is not an active group member"),
    )
)]
pub async fn update(
    State(sprints): State<SprintService>,
    caller: Manager,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<UpdateSprintRequest>,
) -> AppResult<Json<SprintResponse>> {
    let sprint = sprints
        .update(Viewer::of(&caller.session), id, body.into_command()?)
        .await?;
    Ok(Json(sprint.into()))
}
