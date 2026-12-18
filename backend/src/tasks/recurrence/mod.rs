//! Recurring tasks: a rule on a top-level task that repeats it. Each
//! occurrence is a copy of the latest one, created when the previous one is
//! completed (`on_complete`) or on its own date (`on_schedule`). Occurrences
//! are created by background jobs (see the `jobs` module).

pub mod dto;
pub mod handlers;
pub mod model;
pub mod repository;
pub mod service;
pub mod values;

use axum::{Router, routing::get};

pub use service::RecurrenceService;

use crate::{http::paths::recurrence as path, state::AppState};

pub fn routes() -> Router<AppState> {
    Router::new().route(
        path::TASK_RECURRENCE,
        get(handlers::get).put(handlers::set).delete(handlers::stop),
    )
}
