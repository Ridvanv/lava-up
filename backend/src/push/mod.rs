//! Mobile push: FCM, best-effort, data-only.

mod delivery;
mod dto;
pub mod handlers;
mod model;
pub(crate) mod repository;
mod service;

pub use dto::*;
pub use handlers::*;
pub use model::*;
pub use service::{MAX_ACTIVE_DEVICES, PushService};

use crate::{http::paths, state::AppState};
use axum::{
    Router,
    routing::{delete, get},
};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            paths::push::DEVICES,
            get(list_devices).post(register_device),
        )
        .route(paths::push::DEVICE, delete(unregister_device))
        .route(
            paths::push::PREFERENCE,
            get(get_preference).put(set_preference),
        )
}
