//! Group-owned typed rules run by the background worker.
//!
//! REST owns every saved rule and its run history. The worker reads committed
//! task activity, matches rules through the normal services as the system
//! actor "Automation", and records each attempt separately from the change
//! that triggered it.

pub mod config;
pub mod dto;
pub mod handlers;
pub mod model;
pub mod repository;
mod service;

use axum::{
    Router,
    routing::{get, post},
};

use crate::{http::paths, state::AppState};

pub use service::{AutomationDeps, AutomationService};

/// All automation routes, merged once in the HTTP layer.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            paths::automations::GROUP_AUTOMATIONS,
            get(handlers::list).post(handlers::create),
        )
        .route(
            paths::automations::AUTOMATION,
            get(handlers::get)
                .patch(handlers::update)
                .delete(handlers::delete),
        )
        .route(paths::automations::ENABLED, post(handlers::set_enabled))
        .route(paths::automations::RUNS, get(handlers::of_automation))
        .route(paths::automations::TASK_RUNS, get(handlers::of_task))
        .route(paths::automations::TEST, post(handlers::test))
}
