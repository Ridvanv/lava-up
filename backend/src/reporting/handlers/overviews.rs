//! Overview and workbook endpoints for sprints, epics, groups and workspaces.

use axum::{
    Json,
    extract::{Path, State},
};
use uuid::Uuid;

use super::Reader;
use crate::{
    error::AppResult,
    http::{extract::ApiQuery, paths},
    reporting::{
        dto::{OverviewQuery, OverviewResponse},
        model::Scope,
        service::ReportingService,
    },
    workspaces::model::Viewer,
};

/// A sprint's progress, time and field totals, plus recent history.
#[utoipa::path(
    get, path = paths::reporting::SPRINT_OVERVIEW, tag = "reporting",
    params(("id" = Uuid, Path, description = "Sprint id"), OverviewQuery),
    responses(
        (status = 200, body = OverviewResponse), (status = 401), (status = 404),
        (status = 422, description = "Invalid filter"),
    )
)]
pub async fn sprint(
    State(reporting): State<ReportingService>,
    caller: Reader,
    Path(id): Path<Uuid>,
    ApiQuery(query): ApiQuery<OverviewQuery>,
) -> AppResult<Json<OverviewResponse>> {
    let overview = reporting
        .overview(
            Viewer::of(&caller.session),
            Scope::Sprint(id),
            query.into_filters(),
        )
        .await?;
    Ok(Json(overview.into()))
}

/// An epic's progress and the same totals as a sprint overview.
#[utoipa::path(
    get, path = paths::reporting::EPIC_OVERVIEW, tag = "reporting",
    params(("id" = Uuid, Path, description = "Epic id"), OverviewQuery),
    responses(
        (status = 200, body = OverviewResponse), (status = 401), (status = 404),
        (status = 422, description = "Invalid filter"),
    )
)]
pub async fn epic(
    State(reporting): State<ReportingService>,
    caller: Reader,
    Path(id): Path<Uuid>,
    ApiQuery(query): ApiQuery<OverviewQuery>,
) -> AppResult<Json<OverviewResponse>> {
    let overview = reporting
        .overview(
            Viewer::of(&caller.session),
            Scope::Epic(id),
            query.into_filters(),
        )
        .await?;
    Ok(Json(overview.into()))
}

/// A group's totals at any subtask depth.
#[utoipa::path(
    get, path = paths::reporting::GROUP_OVERVIEW, tag = "reporting",
    params(("id" = Uuid, Path, description = "Group id"), OverviewQuery),
    responses(
        (status = 200, body = OverviewResponse), (status = 401), (status = 404),
        (status = 422, description = "Invalid filter"),
    )
)]
pub async fn group(
    State(reporting): State<ReportingService>,
    caller: Reader,
    Path(id): Path<Uuid>,
    ApiQuery(query): ApiQuery<OverviewQuery>,
) -> AppResult<Json<OverviewResponse>> {
    let overview = reporting
        .overview(
            Viewer::of(&caller.session),
            Scope::Group(id),
            query.into_filters(),
        )
        .await?;
    Ok(Json(overview.into()))
}

/// A workspace's totals across every group the caller may see.
#[utoipa::path(
    get, path = paths::reporting::WORKSPACE_OVERVIEW, tag = "reporting",
    params(("id" = Uuid, Path, description = "Workspace id"), OverviewQuery),
    responses(
        (status = 200, body = OverviewResponse), (status = 401), (status = 404),
        (status = 422, description = "Invalid filter"),
    )
)]
pub async fn workspace(
    State(reporting): State<ReportingService>,
    caller: Reader,
    Path(id): Path<Uuid>,
    ApiQuery(query): ApiQuery<OverviewQuery>,
) -> AppResult<Json<OverviewResponse>> {
    let overview = reporting
        .overview(
            Viewer::of(&caller.session),
            Scope::Workspace(id),
            query.into_filters(),
        )
        .await?;
    Ok(Json(overview.into()))
}
