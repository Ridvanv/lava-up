//! REST owns stored notifications and their read state. The typed Connect
//! stream is a hint channel only; reconnect replays from Postgres with a
//! notification cursor. Doc co-editing reuses the same envelope and hub for
//! doc changes and awareness.

use axum::{
    Router,
    routing::{get, post},
};

use crate::state::AppState;

mod dto;
pub mod handlers;
pub mod hub;
pub mod model;
pub mod publisher;
pub mod repository;
pub mod rpc;
mod service;

pub use dto::{NotificationQuery, NotificationResponse, UnreadCountResponse};
pub use handlers::{list, mark_all_read, mark_read, unread_count};
pub use hub::EventHub;
pub use model::{LiveEvent, NewNotification, Notification, NotificationKind};
pub use publisher::LiveJobs;
pub use service::NotificationService;

/// REST routes for stored notifications. The live stream itself is mounted
/// separately as a Connect service (see `rpc::router`).
pub fn routes() -> Router<AppState> {
    Router::new()
        .route(crate::http::paths::live::NOTIFICATIONS, get(list))
        .route(crate::http::paths::live::UNREAD_COUNT, get(unread_count))
        .route(crate::http::paths::live::NOTIFICATION_READ, post(mark_read))
        .route(
            crate::http::paths::live::NOTIFICATIONS_READ_ALL,
            post(mark_all_read),
        )
}
