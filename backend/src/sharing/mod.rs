//! One `shares` table backs both links and grants. Links carry only a SHA-256 hash of the
//! token; grants name an active account. Both are view-only, name one resource,
//! are revoked by writing `revoked_at` and dropping their Redis cache key, and
//! are rechecked against the live resource on every read.

pub mod dto;
pub mod handlers;
pub mod model;
pub mod repository;
pub mod service;

use axum::{
    Router,
    routing::{delete, get, post},
};

pub use service::ShareService;

use crate::{http::paths, state::AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(paths::sharing::COLLECTION, get(handlers::list))
        .route(paths::sharing::LINKS, post(handlers::create_link))
        .route(paths::sharing::GRANTS, post(handlers::create_grant))
        .route(paths::sharing::GRANT_VIEW, post(handlers::view_granted))
        .route(paths::sharing::PUBLIC_VIEW, post(handlers::view_public))
        .route(paths::sharing::ITEM, delete(handlers::revoke))
}
