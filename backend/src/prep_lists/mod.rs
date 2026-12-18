//! Prep lists: reusable checklists for getting a sprint ready. Everyone can see them; holders of
//! `sprints.manage` create, edit and delete them, and pick which list a project's sprints start
//! with (migration 0017).

pub mod dto;
pub mod handlers;
pub mod repository;
pub mod service;

use axum::{
    Router,
    routing::{get, patch},
};

use crate::{http::paths::prep_lists as path, state::AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(path::COLLECTION, get(handlers::list).post(handlers::create))
        .route(path::ITEM, patch(handlers::update).delete(handlers::delete))
}
