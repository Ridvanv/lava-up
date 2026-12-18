//! Typed ConnectRPC implementation of `lavaup.live.v1.LiveService`.

mod docs;
mod docs_write;
mod errors;
mod fields;
mod service;
mod watch;

pub use errors::{connect_error, rest_code};
pub use service::LiveServiceImpl;
pub use watch::parse_cursor;

use std::sync::Arc;

use connectrpc::Router;

use crate::state::AppState;

/// Builds the Connect router mounted under `/api/v1/rpc`.
pub fn router(state: &AppState) -> Router {
    let service = Arc::new(LiveServiceImpl::new(
        state.notifications.clone(),
        state.hub.clone(),
        state.auth.clone(),
        state.config.clone(),
        state.docs_realtime.clone(),
        state.fields.clone(),
        state.tasks.clone(),
        state.groups.clone(),
    ));
    Router::new().add_service(service)
}
