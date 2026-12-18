//! Cursor-paginated run history endpoints.

use axum::{
    Json,
    extract::{Path, Query, State},
};
use uuid::Uuid;

use crate::{
    automations::{AutomationService, dto::RunPage},
    http::paths,
    pagination::{PageQuery, page},
};

use super::Reader;

#[utoipa::path(
    get,
    path = paths::automations::RUNS,
    tag = "automations",
    params(
        ("id" = Uuid, Path, description = "Automation id"),
        PageQuery
    ),
    responses((status = 200, body = RunPage))
)]
pub async fn of_automation(
    State(service): State<AutomationService>,
    caller: Reader,
    Path(id): Path<Uuid>,
    Query(query): Query<PageQuery>,
) -> Result<Json<RunPage>, crate::error::AppError> {
    let page = page(query.limit, query.cursor.as_deref())?;
    Ok(Json(
        service
            .runs_of_automation(super::viewer(&caller), id, page)
            .await?,
    ))
}

#[utoipa::path(
    get,
    path = paths::automations::TASK_RUNS,
    tag = "automations",
    params(
        ("id" = Uuid, Path, description = "Task id"),
        PageQuery
    ),
    responses((status = 200, body = RunPage))
)]
pub async fn of_task(
    State(service): State<AutomationService>,
    caller: Reader,
    Path(id): Path<Uuid>,
    Query(query): Query<PageQuery>,
) -> Result<Json<RunPage>, crate::error::AppError> {
    let page = page(query.limit, query.cursor.as_deref())?;
    Ok(Json(
        service
            .runs_of_task(super::viewer(&caller), id, page)
            .await?,
    ))
}
