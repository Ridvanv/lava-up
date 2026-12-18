//! Read-only overviews, date-board columns and workbook
//! exports. The JSON response is the source of truth; the workbook is built
//! from the same domain value.

pub mod dto;
pub mod export;
pub mod handlers;
pub mod model;
pub mod repository;
pub mod service;
pub mod values;

use axum::{Router, routing::get};

use crate::{http::paths, state::AppState};

pub use service::ReportingService;

/// All reporting routes, merged once in the HTTP layer.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            paths::reporting::GROUP_OVERVIEW,
            get(handlers::overviews::group),
        )
        .route(
            paths::reporting::WORKSPACE_OVERVIEW,
            get(handlers::overviews::workspace),
        )
        .route(
            paths::reporting::SPRINT_OVERVIEW,
            get(handlers::overviews::sprint),
        )
        .route(
            paths::reporting::EPIC_OVERVIEW,
            get(handlers::overviews::epic),
        )
        .route(
            paths::reporting::GROUP_EXPORT,
            get(handlers::exports::group_xlsx),
        )
        .route(
            paths::reporting::WORKSPACE_EXPORT,
            get(handlers::exports::workspace_xlsx),
        )
        .route(
            paths::reporting::GROUP_EXPORT_PDF,
            get(handlers::exports::group_pdf),
        )
        .route(
            paths::reporting::WORKSPACE_EXPORT_PDF,
            get(handlers::exports::workspace_pdf),
        )
        .route(
            paths::reporting::DATE_BOARD,
            get(handlers::board::date_board),
        )
}
