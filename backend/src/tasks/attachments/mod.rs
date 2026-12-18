//! Files on tasks and on their comments. Metadata in Postgres, contents in
//! the object store (see `infra::storage`); downloads always go through the
//! backend's access check. A submodule of `tasks` because it needs the
//! task's access rules and group lock.

pub mod dto;
pub mod handlers;
pub mod model;
pub mod repository;
pub mod service;
pub mod values;

use axum::{
    Router,
    routing::{get, post},
};

pub use service::{AttachmentService, remove_objects};

use crate::{http::paths::attachments as path, state::AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            path::TASK_FILES,
            get(handlers::files::of_task).post(handlers::upload_to_task),
        )
        .route(path::COMMENT_FILES, post(handlers::upload_to_comment))
        .route(
            path::ITEM,
            get(handlers::files::get).delete(handlers::files::delete),
        )
        .route(path::CONTENT, get(handlers::files::content))
}
