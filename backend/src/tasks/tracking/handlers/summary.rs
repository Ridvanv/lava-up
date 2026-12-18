//! A task's time estimate and its time totals.

use axum::{
    Json,
    extract::{Path, State},
};
use uuid::Uuid;

use super::{Reader, editor};
use crate::{
    error::AppResult,
    http::{extract::ApiJson, paths},
    tasks::tracking::{
        dto::{EstimateBody, PlannedMonthBody, TaskTimeResponse},
        service::TimeService,
    },
    workspaces::model::Viewer,
};

/// The task's estimate, and the time logged on it and its subtasks: per user,
/// per day and per week (days in the workspace time zone). `404` if the task
/// is not visible.
#[utoipa::path(
    get, path = paths::tracking::TASK_TIME, tag = "time",
    params(("id" = Uuid, Path, description = "Task id")),
    responses((status = 200, body = TaskTimeResponse), (status = 401), (status = 404))
)]
pub async fn get(
    State(time): State<TimeService>,
    caller: Reader,
    Path(task_id): Path<Uuid>,
) -> AppResult<Json<TaskTimeResponse>> {
    let summary = time.summary(Viewer::of(&caller.session), task_id).await?;
    Ok(Json(summary.into()))
}

/// Sets or clears the task's time estimate. Whoever may edit the task may set
/// it (`403` otherwise); `409` if the task is archived.
#[utoipa::path(
    put, path = paths::tracking::TASK_ESTIMATE, tag = "time",
    params(("id" = Uuid, Path, description = "Task id")),
    request_body = EstimateBody,
    responses(
        (status = 200, body = EstimateBody), (status = 401), (status = 403), (status = 404),
        (status = 409, description = "The task, group or workspace is archived"),
        (status = 422, description = "Not 0 to one year of minutes"),
    )
)]
pub async fn set_estimate(
    State(time): State<TimeService>,
    caller: Reader,
    Path(task_id): Path<Uuid>,
    ApiJson(body): ApiJson<EstimateBody>,
) -> AppResult<Json<EstimateBody>> {
    let minutes = time
        .set_estimate(editor(&caller), task_id, body.into_minutes()?)
        .await?;
    Ok(Json(EstimateBody { minutes }))
}

/// Plans the task in a month of the planning overview, or takes it out with `null`. Whoever may
/// edit the task may set it (`403` otherwise); `409` if the task is archived.
#[utoipa::path(
    put, path = paths::tracking::TASK_PLANNED_MONTH, tag = "time",
    params(("id" = Uuid, Path, description = "Task id")),
    request_body = PlannedMonthBody,
    responses(
        (status = 200, body = PlannedMonthBody), (status = 401), (status = 403), (status = 404),
        (status = 409, description = "The task, group or workspace is archived"),
        (status = 422, description = "Not a YYYY-MM-DD date"),
    )
)]
pub async fn set_planned_month(
    State(time): State<TimeService>,
    caller: Reader,
    Path(task_id): Path<Uuid>,
    ApiJson(body): ApiJson<PlannedMonthBody>,
) -> AppResult<Json<PlannedMonthBody>> {
    let month = time
        .set_planned_month(editor(&caller), task_id, body.into_month()?)
        .await?;
    Ok(Json(PlannedMonthBody {
        planned_month: month.map(crate::tasks::values::format_date),
    }))
}
