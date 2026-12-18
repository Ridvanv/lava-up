pub mod dto;
pub mod handlers;
pub mod model;
pub mod repository;
pub mod service;

use crate::{http::paths, state::AppState};
use axum::{
    Router,
    routing::{get, post},
};

pub use service::TemplateService;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            paths::templates::WORKSPACE_TEMPLATES,
            get(handlers::list).post(handlers::create),
        )
        .route(
            paths::templates::TEMPLATE,
            get(handlers::get).patch(handlers::update),
        )
        .route(paths::templates::ARCHIVE, post(handlers::archive))
        .route(paths::templates::RESTORE, post(handlers::restore))
        .route(paths::templates::INSTANTIATE, post(handlers::instantiate))
}
