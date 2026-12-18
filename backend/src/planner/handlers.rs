//! Planner endpoints: the workload overview, capacity and time off.
//! Anyone sets their own capacity and time off; others need `workspaces.manage`.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use sqlx::PgPool;
use uuid::Uuid;

use super::{dto::*, repository};
use crate::{
    auth::{Authorized, require::ViewWork},
    error::{AppError, AppResult},
    http::{extract::ApiJson, paths},
    workspaces::model::Viewer,
};

fn may_edit(viewer: Viewer, user_id: Uuid) -> AppResult<()> {
    if viewer.user_id == user_id || viewer.sees_all {
        Ok(())
    } else {
        Err(AppError::Forbidden)
    }
}

#[utoipa::path(get, path = paths::planner::PLANNER, tag = "planner", params(PlannerQuery),
    responses((status = 200, body = PlannerResponse), (status = 422)))]
pub async fn overview(
    State(db): State<PgPool>,
    caller: Authorized<ViewWork>,
    Query(query): Query<PlannerQuery>,
) -> AppResult<Json<PlannerResponse>> {
    let (from, to) = query.range()?;
    let viewer = caller.viewer();
    let team = repository::team(&db).await?;
    Ok(Json(PlannerResponse {
        team_workspace_id: team,
        members: repository::members(&db, team)
            .await?
            .into_iter()
            .map(Into::into)
            .collect(),
        time_off: repository::time_off(&db, from, to)
            .await?
            .into_iter()
            .map(Into::into)
            .collect(),
        tasks: repository::tasks(
            &db,
            from,
            to,
            query.unscheduled,
            viewer.sees_all,
            viewer.user_id,
        )
        .await?
        .into_iter()
        .map(Into::into)
        .collect(),
    }))
}

#[utoipa::path(put, path = paths::planner::CAPACITY, tag = "planner", params(("user_id" = Uuid, Path)),
    request_body = PlannerCapacityBody,
    responses((status = 200, body = PlannerCapacityBody), (status = 403), (status = 409, description = "No team space yet"), (status = 422)))]
pub async fn set_capacity(
    State(db): State<PgPool>,
    caller: Authorized<ViewWork>,
    Path(user_id): Path<Uuid>,
    ApiJson(body): ApiJson<PlannerCapacityBody>,
) -> AppResult<Json<PlannerCapacityBody>> {
    may_edit(caller.viewer(), user_id)?;
    body.validate()?;
    let team = repository::team(&db)
        .await?
        .ok_or_else(|| AppError::conflict("Create the team space first."))?;
    repository::set_capacity(
        &db,
        team,
        user_id,
        body.weekly_capacity_minutes,
        body.work_days,
    )
    .await?;
    Ok(Json(body))
}

#[utoipa::path(post, path = paths::planner::TIME_OFF, tag = "planner", request_body = CreateTimeOffRequest,
    responses((status = 201, body = TimeOffResponse), (status = 403), (status = 422)))]
pub async fn create_time_off(
    State(db): State<PgPool>,
    caller: Authorized<ViewWork>,
    ApiJson(body): ApiJson<CreateTimeOffRequest>,
) -> AppResult<(StatusCode, Json<TimeOffResponse>)> {
    let viewer = caller.viewer();
    let user_id = body.user_id.unwrap_or(viewer.user_id);
    may_edit(viewer, user_id)?;
    let (start, end) = body.dates()?;
    let note = body.note()?;
    let row = repository::insert_time_off(
        &db,
        user_id,
        start,
        end,
        body.kind,
        note.as_deref(),
        viewer.user_id,
    )
    .await?;
    Ok((StatusCode::CREATED, Json(row.into())))
}

#[utoipa::path(delete, path = paths::planner::TIME_OFF_ITEM, tag = "planner", params(("id" = Uuid, Path)),
    responses((status = 204), (status = 403), (status = 404)))]
pub async fn delete_time_off(
    State(db): State<PgPool>,
    caller: Authorized<ViewWork>,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    let owner = repository::time_off_owner(&db, id)
        .await?
        .ok_or(AppError::NotFound)?;
    may_edit(caller.viewer(), owner)?;
    repository::delete_time_off(&db, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
