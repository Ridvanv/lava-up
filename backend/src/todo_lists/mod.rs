pub mod dto;
pub mod handlers;
pub mod model;
pub mod repository;
pub mod service;

use crate::{http::paths, state::AppState};
use axum::{
    Router,
    routing::{get, post},
};

pub use service::TodoListService;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            paths::todo_lists::WORKSPACE_TODO_LISTS,
            get(handlers::list).post(handlers::create),
        )
        .route(
            paths::todo_lists::TODO_LIST,
            get(handlers::get).patch(handlers::update),
        )
        .route(paths::todo_lists::ARCHIVE, post(handlers::archive))
        .route(paths::todo_lists::RESTORE, post(handlers::restore))
        .route(
            paths::todo_lists::ITEMS,
            get(handlers::list_items).post(handlers::create_item),
        )
        .route(
            paths::todo_lists::ITEM,
            axum::routing::patch(handlers::update_item).delete(handlers::delete_item),
        )
}
