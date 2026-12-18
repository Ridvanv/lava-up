//! Tags: one tag list per workspace, seeded by the database with Bug,
//! Feature and Urgent. Anyone who can see a workspace may add tags to its
//! list; they can then be put on the workspace itself, its groups and its
//! tasks, and never on anything in another workspace.
//!
//! A sub-module of `workspaces` (not a top-level module) because a tag list
//! belongs to a workspace, like its members: workspace and group responses
//! carry their tags, and tags need the workspace's access rules, so a separate
//! module would depend on `workspaces` and back again.

pub mod dto;
pub mod handlers;
pub mod model;
pub mod repository;
pub mod service;
pub mod values;

use axum::{
    Router,
    routing::{get, put},
};

pub use service::TagService;

use crate::{http::paths, state::AppState};
use handlers::{applied, catalogue};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            paths::workspaces::TAGS,
            get(catalogue::list).post(catalogue::create),
        )
        .route(
            paths::workspaces::APPLIED_TAG,
            put(applied::add).delete(applied::remove),
        )
        .route(
            paths::tags::ITEM,
            get(catalogue::get)
                .patch(catalogue::update)
                .delete(catalogue::delete),
        )
}
