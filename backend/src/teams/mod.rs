//! Teams: named groups of people across the company ("Frontend", "Design"). Everyone can see
//! them; holders of `groups.manage` create and edit them. A team added to a list (group) stays
//! linked: the database keeps the list's members in step with the team (migration 0016).

pub mod dto;
pub mod handlers;
pub mod repository;
pub mod service;

use axum::{
    Router,
    routing::{get, patch, put},
};

use crate::{http::paths::teams as path, state::AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(path::COLLECTION, get(handlers::list).post(handlers::create))
        .route(path::ITEM, patch(handlers::update).delete(handlers::delete))
        .route(
            path::MEMBER,
            put(handlers::add_member).delete(handlers::remove_member),
        )
}
