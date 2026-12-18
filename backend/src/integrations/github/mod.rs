pub mod dto;
pub mod handlers;
pub mod model;
pub mod repository;
pub mod service;

use axum::{
    Router,
    routing::{delete, get, post},
};

use crate::{http::paths, state::AppState};

pub use service::GitHubService;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            paths::github::TASK_LINKS,
            get(handlers::list_task_links).post(handlers::create_task_link),
        )
        .route(paths::github::TASK_LINK, delete(handlers::delete_task_link))
        .route(paths::github::CREATE_BRANCH, post(handlers::create_branch))
        .route(paths::github::WEBHOOK, post(handlers::webhook))
}
