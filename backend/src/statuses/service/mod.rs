//! Status use cases.
//!
//! Statuses belong to a group, so the group decides access: whoever can see
//! the group (see `groups`) can read its statuses, and changes also need
//! `statuses.manage` (checked by the handlers). Every change locks the group
//! row first, which serializes all workflow changes of one group: positions
//! and the default can never race.
//!
//! A group's active statuses are read on every board and task screen and
//! change rarely, so that list is cached in Redis for [`CACHE_TTL`]. Every
//! change deletes the entry after its commit; if that delete fails (Redis
//! down), the TTL bounds how long a stale list can be served. Access is
//! always checked against Postgres first. Archived statuses are not cached.

mod manage;
mod order;
mod space;

pub use manage::{CreateStatus, UpdateStatus};
pub use space::{SpaceStatus, SpaceWorkflow};

use std::time::Duration;

use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{model::Status, repository};
use crate::{
    db,
    error::{AppError, AppResult},
    groups::{self, model::LockedGroup},
    infra::cache::Cache,
    workspaces::model::Viewer,
};

/// Keeps a board readable and the status list unpaginated.
pub const MAX_STATUSES_PER_GROUP: i64 = 50;

/// How long a cached status list may be served without a change.
pub const CACHE_TTL: Duration = Duration::from_secs(300);
const CACHE_MODULE: &str = "statuses";

#[derive(Clone)]
pub struct StatusService {
    db: PgPool,
    cache: Cache,
}

impl StatusService {
    pub fn new(db: PgPool, cache: Cache) -> Self {
        Self { db, cache }
    }

    /// A group's statuses in board order: the active ones, or the archived
    /// ones when `archived`. `404` if the viewer cannot see the group.
    pub async fn list(
        &self,
        viewer: Viewer,
        group_id: Uuid,
        archived: bool,
    ) -> AppResult<Vec<Status>> {
        groups::repository::find_visible(&self.db, group_id, viewer.user_id, viewer.sees_all)
            .await?
            .ok_or(AppError::NotFound)?;
        if archived {
            return Ok(repository::list(&self.db, group_id, true).await?);
        }
        let db = &self.db;
        Ok(self
            .cache
            .get_or_load(&self.cache_key(group_id), CACHE_TTL, || async move {
                repository::list(db, group_id, false).await.map(Some)
            })
            .await?
            .unwrap_or_default())
    }

    fn cache_key(&self, group_id: Uuid) -> String {
        self.cache.key(CACHE_MODULE, &group_id.to_string())
    }

    /// Drops the cached list. Call after the change is committed.
    async fn forget(&self, group_id: Uuid) {
        self.cache.delete(&[self.cache_key(group_id)]).await;
    }

    /// One status. `404` if it does not exist or its group is not visible.
    pub async fn get(&self, viewer: Viewer, id: Uuid) -> AppResult<Status> {
        let status = repository::find(&self.db, id)
            .await?
            .ok_or(AppError::NotFound)?;
        groups::repository::find_visible(
            &self.db,
            status.group_id,
            viewer.user_id,
            viewer.sees_all,
        )
        .await?
        .ok_or(AppError::NotFound)?;
        Ok(status)
    }
}

/// Locks a group the viewer can see and checks that its workflow may change.
async fn lock_group(
    connection: &mut PgConnection,
    viewer: Viewer,
    group_id: Uuid,
) -> AppResult<LockedGroup> {
    let locked =
        groups::repository::lock_visible(connection, group_id, viewer.user_id, viewer.sees_all)
            .await?
            .ok_or(AppError::NotFound)?;
    locked.ensure_changeable()?;
    Ok(locked)
}

/// Locks the status's group (see [`lock_group`]) and returns the status as
/// it is under that lock.
async fn lock_status(connection: &mut PgConnection, viewer: Viewer, id: Uuid) -> AppResult<Status> {
    let group_id = repository::find(&mut *connection, id)
        .await?
        .ok_or(AppError::NotFound)?
        .group_id;
    lock_group(connection, viewer, group_id).await?;
    // Re-read under the group lock; a status never moves to another group.
    repository::find(connection, id)
        .await?
        .ok_or(AppError::NotFound)
}

/// Turns a duplicate name into `409`; other errors pass through.
fn name_conflict(error: sqlx::Error) -> AppError {
    if db::is_unique_violation(&error, repository::NAME_UNIQUE_INDEX) {
        AppError::conflict("A status with this name already exists in this group.")
    } else {
        error.into()
    }
}
