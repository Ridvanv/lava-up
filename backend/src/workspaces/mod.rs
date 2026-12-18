//! Workspaces: the top-level container for all work (like ClickUp).
//!
//! Admins manage workspaces and their members; other users see only the
//! workspaces they belong to. Groups and everything below them live
//! inside a workspace.

pub mod dto;
pub mod folders;
pub mod handlers;
pub mod model;
pub mod planning;
pub mod repository;
pub mod service;
pub mod tags;
pub mod values;

use axum::{
    Router,
    routing::{get, post, put},
};

pub use service::WorkspaceService;

use crate::{http::paths::workspaces as path, state::AppState};
use folders::handlers as folder_handlers;
use handlers::{members, point_scale, time_zone, workspaces};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            path::COLLECTION,
            get(workspaces::list).post(workspaces::create),
        )
        .route(path::ITEM, get(workspaces::get).patch(workspaces::update))
        .route(path::ARCHIVE, post(workspaces::archive))
        .route(path::RESTORE, post(workspaces::restore))
        .route(path::MEMBERS, get(members::list))
        .route(path::MEMBER, put(members::add).delete(members::remove))
        .route(
            path::POINT_SCALE,
            get(point_scale::get).put(point_scale::set),
        )
        .route(path::TIME_ZONE, get(time_zone::get).put(time_zone::set))
        .route(
            path::FOLDERS,
            get(folder_handlers::list).post(folder_handlers::create),
        )
        .route(path::FOLDER, axum::routing::patch(folder_handlers::update))
        .route(path::FOLDER_ARCHIVE, post(folder_handlers::archive))
        .route(path::FOLDER_RESTORE, post(folder_handlers::restore))
        .route(path::HIERARCHY, get(folder_handlers::hierarchy))
        .route(path::PLANNING, get(planning::handlers::get))
        .route(
            path::TEAM,
            get(planning::handlers::team).post(planning::handlers::create_team),
        )
        .route(path::MEMBER_CAPACITY, put(planning::handlers::set_capacity))
        .route(path::PLAN_SPRINT, post(planning::handlers::plan_sprint))
        .merge(tags::routes())
}
