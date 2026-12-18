//! A workspace membership can cap the global role, a custom field can be hidden
//! from ordinary members, and a workspace can switch off a fixed set of
//! features. All three are resolved from Postgres on every request.

pub mod enforce;
pub mod handlers;
pub mod model;
pub mod permission;
pub mod repository;
pub mod service;

use axum::{Router, routing::get};

pub use service::AccessService;

use crate::{http::paths, state::AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(paths::auth::ACCESS, get(handlers::me))
        .route(
            paths::workspaces::MEMBER_ROLE,
            get(handlers::get_role).put(handlers::put_role),
        )
        .route(
            paths::workspaces::FIELD_VISIBILITY,
            get(handlers::fields).put(handlers::put_field),
        )
        .route(
            paths::workspaces::FEATURES,
            get(handlers::features).put(handlers::put_features),
        )
}
