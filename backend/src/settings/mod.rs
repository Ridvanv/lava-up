//! Workspace settings (the instance): its profile and the integrations an admin connects from
//! the settings page. GitHub and OneDrive read their effective configuration from here.

mod cipher;
pub mod dto;
pub mod handlers;
pub mod model;
pub mod repository;
mod service;

use axum::{
    Router,
    routing::{get, post, put},
};

use crate::{http::paths::settings as path, state::AppState};

pub use service::SettingsService;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            path::PROFILE,
            get(handlers::profile).put(handlers::update_profile),
        )
        .route(path::INTEGRATIONS, get(handlers::integrations))
        .route(
            path::GITHUB,
            put(handlers::update_github).delete(handlers::disconnect_github),
        )
        .route(path::GITHUB_TEST, post(handlers::test_github))
        .route(
            path::ONEDRIVE,
            put(handlers::update_onedrive).delete(handlers::disconnect_onedrive),
        )
        .route(
            path::FCM,
            put(handlers::update_fcm).delete(handlers::disconnect_fcm),
        )
        .route(path::FCM_TEST, post(handlers::test_fcm))
        .route(
            path::SPACE_REPO,
            put(handlers::set_space_repo).delete(handlers::clear_space_repo),
        )
}
