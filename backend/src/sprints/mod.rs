//! Sprints: time boxes of a group's work.
//!
//! A sprint belongs to one group and goes `planned` → `active` →
//! `completed`; several sprints of a group may be active at once. Holders of
//! `sprints.manage` (Admin, Project Manager) plan, edit, start and complete
//! them; whoever can see the group reads them. Every sprint has a lead, a
//! member of the group. A task is in at most one sprint (`tasks.sprint_id`,
//! `NULL` is the backlog) and subtasks always share their parent's sprint.
//! Completing a sprint moves its unfinished tasks to the backlog or another
//! open sprint of the group. Holders of `backlog.manage` (Admin, Project
//! Manager, Product Owner) plan top-level tasks into open sprints and back
//! to the backlog.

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

pub use service::SprintService;

use crate::{http::paths::sprints as path, state::AppState};
use handlers::{lifecycle, planning, point_locks, sprints};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            path::GROUP_SPRINTS,
            get(sprints::list).post(sprints::create),
        )
        .route(path::ITEM, get(sprints::get).patch(sprints::update))
        .route(path::START, post(lifecycle::start))
        .route(path::COMPLETE, post(lifecycle::complete))
        .route(
            path::POINT_LOCK,
            put(point_locks::lock_points).delete(point_locks::unlock_points),
        )
        .route(
            path::BACKLOG_POINT_LOCK,
            get(point_locks::backlog_lock)
                .put(point_locks::lock_backlog_points)
                .delete(point_locks::unlock_backlog_points),
        )
        .route(path::TASKS, post(planning::add_tasks))
        .route(path::BACKLOG, post(planning::return_to_backlog))
}
