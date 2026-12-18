//! The work log of a task: notes written when it moves into a status that asks for one
//! (such as "Acceptance"), plus notes added later.

pub mod handlers;
pub mod repository;

use axum::{Router, routing::get};

use crate::{http::paths::work_notes as path, state::AppState};

pub fn routes() -> Router<AppState> {
    Router::new().route(path::NOTES, get(handlers::list).post(handlers::create))
}
