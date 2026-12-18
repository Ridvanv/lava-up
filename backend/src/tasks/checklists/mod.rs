//! Checklists inside a task: named, ordered lists of items with one level of
//! nested items, an optional assignee per item and a done state. Not tasks
//! themselves; a task's responses carry a done/total summary.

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

pub use service::ChecklistService;

use crate::{http::paths::checklists as path, state::AppState};
use handlers::{checklists, items};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            path::TASK_CHECKLISTS,
            get(checklists::list).post(checklists::create),
        )
        .route(path::TASK_CHECKLIST_ORDER, put(checklists::reorder))
        .route(
            path::ITEM,
            patch(checklists::rename).delete(checklists::delete),
        )
        .route(path::ITEMS, post(items::create))
        .route(path::ITEM_ORDER, put(items::reorder))
        .route(
            path::CHECKLIST_ITEM,
            patch(items::update).delete(items::delete),
        )
}
