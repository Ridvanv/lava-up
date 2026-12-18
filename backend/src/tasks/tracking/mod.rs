//! Time tracking on tasks: time entries (timed or logged by hand), task
//! estimates, and totals per user, day, week and task. Anyone who can see a
//! task logs time on it; users change their own time and managers change
//! anyone's. A submodule of `tasks` because it needs the task's access rules
//! and group lock.

pub mod dto;
pub mod handlers;
pub mod model;
pub mod repository;
pub mod service;
pub mod values;

use axum::{
    Router,
    routing::{get, patch, post, put},
};

pub use service::TimeService;

use crate::{http::paths::tracking as path, state::AppState};
use handlers::{entries, mine, summary, timer};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            path::TASK_ENTRIES,
            get(entries::list_of_task).post(entries::create_manual),
        )
        .route(path::TASK_TIMER, post(timer::start))
        .route(path::TASK_TIME, get(summary::get))
        .route(path::TASK_ESTIMATE, put(summary::set_estimate))
        .route(path::TASK_PLANNED_MONTH, put(summary::set_planned_month))
        .route(path::ENTRY, patch(entries::update).delete(entries::delete))
        .route(path::ENTRY_STOP, post(timer::stop))
        .route(path::MY_ENTRIES, get(mine::entries))
        .route(path::MY_TOTALS, get(mine::totals))
}
