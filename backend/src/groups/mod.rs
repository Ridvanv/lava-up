//! Groups: teams or working units inside a workspace.
//!
//! Members of a group see it and (in later weeks) its statuses, sprints and
//! tasks; admins see every group. Holders of `groups.manage` (Admin, Project
//! Manager) create groups in their workspaces and manage the groups they can
//! see. Only workspace members can join a workspace's groups.

pub mod dto;
pub mod handlers;
pub mod model;
pub mod repository;
pub mod service;
pub mod values;

use axum::{
    Router,
    routing::{get, post, put},
};

pub use service::GroupService;

use crate::{http::paths::groups as path, state::AppState};
use handlers::{groups, members, tags, teams};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            path::WORKSPACE_GROUPS,
            get(groups::list).post(groups::create),
        )
        .route(path::ITEM, get(groups::get).patch(groups::update))
        .route(path::ARCHIVE, post(groups::archive))
        .route(path::RESTORE, post(groups::restore))
        .route(path::MEMBERS, get(members::list))
        .route(path::MEMBER, put(members::add).delete(members::remove))
        .route(path::TAG, put(tags::add).delete(tags::remove))
        .route(path::TEAMS, get(teams::list_teams))
        .route(path::TEAM, put(teams::add_team).delete(teams::remove_team))
}
