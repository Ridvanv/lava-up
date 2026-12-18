//! Links between tasks of one workspace: "blocks" (with "blocked by" seen
//! from the other side) and "relates to". A link is shown only to callers
//! who can see both tasks. A submodule of `tasks` because it needs the
//! task's access rules and group lock.

pub mod dto;
pub mod handlers;
pub mod model;
pub mod repository;
pub mod service;

use axum::{
    Router,
    routing::{delete, get},
};

pub use service::LinkService;

use crate::{http::paths::links as path, state::AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            path::TASK_LINKS,
            get(handlers::of_task).post(handlers::create),
        )
        .route(path::ITEM, delete(handlers::delete))
        .route(path::GROUP_LINKS, get(handlers::of_group))
}
