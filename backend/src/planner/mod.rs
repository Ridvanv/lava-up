//! The planner: everyone's capacity, working days, time off and scheduled work.

pub mod dto;
pub mod handlers;
pub mod model;
pub mod repository;

use axum::{
    Router,
    routing::{delete, get, post, put},
};

use crate::{http::paths::planner as path, state::AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(path::PLANNER, get(handlers::overview))
        .route(path::CAPACITY, put(handlers::set_capacity))
        .route(path::TIME_OFF, post(handlers::create_time_off))
        .route(path::TIME_OFF_ITEM, delete(handlers::delete_time_off))
}
