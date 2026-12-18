//! Comments on tasks, with @mentions (`<@user-id>`). Anyone who can see a
//! task comments on it; authors edit and delete their own comments, and
//! holders of `comments.moderate` (Admin) delete any. A submodule of `tasks`
//! because it needs the task's access rules and group lock.

pub mod dto;
pub mod handlers;
pub mod model;
pub mod repository;
pub mod service;
pub mod values;

use axum::{
    Router,
    routing::{get, patch},
};

pub use service::CommentService;

use crate::{http::paths::comments as path, state::AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            path::TASK_COMMENTS,
            get(handlers::list).post(handlers::create),
        )
        .route(path::ITEM, patch(handlers::update).delete(handlers::delete))
}
