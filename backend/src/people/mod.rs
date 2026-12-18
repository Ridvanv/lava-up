//! People: statuses, presence, and a person's profile (their activity, open tasks and comments).

pub mod dto;
pub mod handlers;
pub mod presence;
pub mod repository;

use axum::{
    Router,
    routing::{get, post, put},
};

use crate::{http::paths::people as path, state::AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(path::PRESENCE, get(handlers::presence))
        .route(path::HEARTBEAT, post(handlers::heartbeat))
        .route(
            path::MY_STATUS,
            put(handlers::set_status).delete(handlers::clear_status),
        )
        .route(
            path::MY_PROFILE,
            axum::routing::patch(handlers::update_profile),
        )
        .route(path::PROFILE, get(handlers::profile))
        .route(path::ACTIVITY, get(handlers::activity))
        .route(path::TASKS, get(handlers::tasks))
        .route(path::COMMENTS, get(handlers::comments))
}
