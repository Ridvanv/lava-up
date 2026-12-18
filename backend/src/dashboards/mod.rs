//! Saved widgets hold typed, validated
//! configurations; their data is recomputed for each viewer on every read.

pub mod config;
pub mod dto;
pub mod handlers;
pub mod model;
pub mod repository;
pub mod service;

use axum::{
    Router,
    routing::{get, patch, post, put},
};

use crate::{http::paths, state::AppState};

pub use service::DashboardService;

/// All dashboard routes, merged once in the HTTP layer.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            paths::dashboards::WORKSPACE_DASHBOARDS,
            get(handlers::dashboards::list).post(handlers::dashboards::create),
        )
        .route(
            paths::dashboards::DASHBOARD,
            get(handlers::dashboards::get)
                .patch(handlers::dashboards::update)
                .delete(handlers::dashboards::delete),
        )
        .route(
            paths::dashboards::ARCHIVE,
            post(handlers::dashboards::archive),
        )
        .route(
            paths::dashboards::RESTORE,
            post(handlers::dashboards::restore),
        )
        .route(paths::dashboards::WIDGETS, post(handlers::widgets::create))
        .route(
            paths::dashboards::WIDGET,
            patch(handlers::widgets::update).delete(handlers::widgets::delete),
        )
        .route(paths::dashboards::LAYOUT, put(handlers::widgets::layout))
        .route(
            paths::dashboards::DATA,
            get(handlers::widgets::dashboard_data),
        )
        .route(
            paths::dashboards::WIDGET_DATA,
            get(handlers::widgets::widget_data),
        )
}
