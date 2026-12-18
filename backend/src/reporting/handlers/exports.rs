//! Overview downloads: Excel workbooks and server-rendered PDFs.

use axum::{
    extract::{Path, State},
    response::Response,
};
use uuid::Uuid;

use super::{Reader, pdf, xlsx};
use crate::{
    error::AppResult,
    http::{extract::ApiQuery, paths},
    reporting::{dto::OverviewQuery, model::Scope, service::ReportingService},
    workspaces::model::Viewer,
};

/// The group overview as an `.xlsx` download.
#[utoipa::path(
    get, path = paths::reporting::GROUP_EXPORT, tag = "reporting",
    params(("id" = Uuid, Path, description = "Group id"), OverviewQuery),
    responses(
        (status = 200, description = "The overview as a workbook",
            content_type = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
        (status = 401), (status = 404), (status = 422, description = "Invalid filter"),
    )
)]
pub async fn group_xlsx(
    State(reporting): State<ReportingService>,
    caller: Reader,
    Path(id): Path<Uuid>,
    ApiQuery(query): ApiQuery<OverviewQuery>,
) -> AppResult<Response> {
    let bytes = reporting
        .export(
            Viewer::of(&caller.session),
            Scope::Group(id),
            query.into_filters(),
        )
        .await?;
    xlsx(bytes, &format!("group-{id}-overview.xlsx"))
}

/// The workspace overview as an `.xlsx` download.
#[utoipa::path(
    get, path = paths::reporting::WORKSPACE_EXPORT, tag = "reporting",
    params(("id" = Uuid, Path, description = "Workspace id"), OverviewQuery),
    responses(
        (status = 200, description = "The overview as a workbook",
            content_type = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
        (status = 401), (status = 404), (status = 422, description = "Invalid filter"),
    )
)]
pub async fn workspace_xlsx(
    State(reporting): State<ReportingService>,
    caller: Reader,
    Path(id): Path<Uuid>,
    ApiQuery(query): ApiQuery<OverviewQuery>,
) -> AppResult<Response> {
    let bytes = reporting
        .export(
            Viewer::of(&caller.session),
            Scope::Workspace(id),
            query.into_filters(),
        )
        .await?;
    xlsx(bytes, &format!("workspace-{id}-overview.xlsx"))
}

/// Downloads the group overview as a server-rendered PDF.
#[utoipa::path(
    get, path = paths::reporting::GROUP_EXPORT_PDF, tag = "reporting",
    params(("id" = Uuid, Path, description = "Group id"), OverviewQuery),
    responses(
        (status = 200, description = "The overview as a PDF",
            content_type = "application/pdf"),
        (status = 401), (status = 404), (status = 422, description = "Invalid filter"),
    )
)]
pub async fn group_pdf(
    State(reporting): State<ReportingService>,
    caller: Reader,
    Path(id): Path<Uuid>,
    ApiQuery(query): ApiQuery<OverviewQuery>,
) -> AppResult<Response> {
    let bytes = reporting
        .export_pdf(
            Viewer::of(&caller.session),
            Scope::Group(id),
            query.into_filters(),
        )
        .await?;
    pdf(bytes, &format!("group-{id}-overview.pdf"))
}

/// Downloads the workspace overview as a server-rendered PDF.
#[utoipa::path(
    get, path = paths::reporting::WORKSPACE_EXPORT_PDF, tag = "reporting",
    params(("id" = Uuid, Path, description = "Workspace id"), OverviewQuery),
    responses(
        (status = 200, description = "The overview as a PDF",
            content_type = "application/pdf"),
        (status = 401), (status = 404), (status = 422, description = "Invalid filter"),
    )
)]
pub async fn workspace_pdf(
    State(reporting): State<ReportingService>,
    caller: Reader,
    Path(id): Path<Uuid>,
    ApiQuery(query): ApiQuery<OverviewQuery>,
) -> AppResult<Response> {
    let bytes = reporting
        .export_pdf(
            Viewer::of(&caller.session),
            Scope::Workspace(id),
            query.into_filters(),
        )
        .await?;
    pdf(bytes, &format!("workspace-{id}-overview.pdf"))
}
