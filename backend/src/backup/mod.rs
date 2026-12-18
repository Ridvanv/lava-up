mod archive;
pub mod jobs;
pub mod model;
mod onedrive;
pub mod repository;
mod run;
pub mod service;

use crate::{http::paths, state::AppState};
use axum::{
    Router,
    routing::{get, post},
};

pub use service::OneDriveBackupService;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(paths::backup::ONEDRIVE_RUNS, get(handlers::list_runs))
        .route(paths::backup::ONEDRIVE_TRIGGER, post(handlers::trigger))
}

pub mod handlers;
