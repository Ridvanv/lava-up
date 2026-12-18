//! Search over tasks (key, title, description) and doc pages (title, text),
//! with Postgres full-text search (`search_vector` columns and GIN indexes).
//! Only what the caller can see is returned, best matches first, cursor-paginated.

pub mod dto;
pub mod handlers;
pub mod repository;
pub mod service;

use axum::{Router, routing::get};

pub use service::SearchService;

use crate::{http::paths::search as path, state::AppState};

pub fn routes() -> Router<AppState> {
    Router::new().route(path::WORKSPACE_SEARCH, get(handlers::search))
}
