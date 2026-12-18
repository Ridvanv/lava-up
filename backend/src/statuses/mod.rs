//! Custom statuses: each group's own workflow (board columns).
//!
//! Every group starts with the default workflow (To Do, In Progress, In
//! Review, Done), seeded by the database when the group is created. Holders
//! of `statuses.manage` (Admin, Project Manager) change it in the groups they
//! can see. Each status has one of four fixed categories, which later weeks
//! use for progress and reporting.

pub mod dto;
pub mod handlers;
pub mod model;
pub mod repository;
pub mod service;
pub mod values;

use axum::{
    Router,
    routing::{get, post, put},
};

pub use service::StatusService;

use crate::{http::paths::statuses as path, state::AppState};
use handlers::{board, space, statuses};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(path::GROUP_STATUSES, get(board::list).post(board::create))
        .route(path::ORDER, put(board::reorder))
        .route(
            path::ITEM,
            get(statuses::get)
                .patch(statuses::update)
                .delete(statuses::delete),
        )
        .route(path::ARCHIVE, post(statuses::archive))
        .route(path::RESTORE, post(statuses::restore))
        .route(
            path::SPACE_STATUSES,
            get(space::space_list)
                .post(space::space_add)
                .patch(space::space_update),
        )
}
