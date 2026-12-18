//! Epics: a group's large pieces of work, collecting tasks across sprints.
//!
//! Epics are used instead of folders and lists inside a group. Holders of
//! `backlog.manage` (Admin, Project Manager, Product Owner) create, edit,
//! archive and restore them; whoever can see the group reads them. A task
//! belongs to at most one epic of its own group (`tasks.epic_id`, set with
//! `PUT /tasks/{id}/epic`) and subtasks always share their parent's epic.
//! Progress is counted from the tasks' status categories, never entered.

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

pub use service::EpicService;

use crate::{http::paths::epics as path, state::AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            path::GROUP_EPICS,
            get(handlers::list).post(handlers::create),
        )
        .route(path::ITEM, get(handlers::get).patch(handlers::update))
        .route(path::ARCHIVE, post(handlers::archive))
        .route(path::RESTORE, post(handlers::restore))
}
