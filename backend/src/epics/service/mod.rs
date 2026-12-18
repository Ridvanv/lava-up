//! Epic use cases.
//!
//! Epics belong to a group, so the group decides access: whoever can see
//! the group (see `groups`) can read its epics; anything else is `404`.
//! Holders of `backlog.manage` (Admin, Project Manager, Product Owner)
//! create, edit, archive and restore epics of groups they can see (checked
//! by the handlers). Every change locks the group row first, the same lock
//! task changes take. Epics of an archived group or workspace are read-only
//! (`409`); archived epics are read-only and take no new tasks.

mod manage;

pub use manage::{CreateEpic, UpdateEpic};

use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{model::Epic, repository};
use crate::{
    db,
    error::{AppError, AppResult},
    groups,
    pagination::PageRequest,
    workspaces::model::Viewer,
};

#[derive(Clone)]
pub struct EpicService {
    db: PgPool,
}

impl EpicService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    /// A group's active (or archived) epics in creation order, with their
    /// progress. `404` if the viewer cannot see the group.
    pub async fn list(
        &self,
        viewer: Viewer,
        group_id: Uuid,
        archived: bool,
        page: PageRequest,
    ) -> AppResult<Vec<Epic>> {
        groups::repository::find_visible(&self.db, group_id, viewer.user_id, viewer.sees_all)
            .await?
            .ok_or(AppError::NotFound)?;
        Ok(repository::list(&self.db, group_id, archived, page).await?)
    }

    /// One epic. `404` if it does not exist or its group is not visible.
    pub async fn get(&self, viewer: Viewer, id: Uuid) -> AppResult<Epic> {
        let epic = repository::find(&self.db, id)
            .await?
            .ok_or(AppError::NotFound)?;
        groups::repository::find_visible(&self.db, epic.group_id, viewer.user_id, viewer.sees_all)
            .await?
            .ok_or(AppError::NotFound)?;
        Ok(epic)
    }
}

/// Locks a group the viewer can see and checks that its epics may change.
async fn lock_group(
    connection: &mut PgConnection,
    viewer: Viewer,
    group_id: Uuid,
) -> AppResult<()> {
    groups::repository::lock_visible(connection, group_id, viewer.user_id, viewer.sees_all)
        .await?
        .ok_or(AppError::NotFound)?
        .ensure_changeable()
}

/// Locks the epic's group (see [`lock_group`]) and returns the epic as it is
/// under that lock.
async fn lock_epic(connection: &mut PgConnection, viewer: Viewer, id: Uuid) -> AppResult<Epic> {
    let group_id = repository::find(&mut *connection, id)
        .await?
        .ok_or(AppError::NotFound)?
        .group_id;
    lock_group(connection, viewer, group_id).await?;
    // Re-read under the group lock; an epic never moves to another group.
    reload(connection, id).await
}

async fn reload(connection: &mut PgConnection, id: Uuid) -> AppResult<Epic> {
    repository::find(connection, id)
        .await?
        .ok_or(AppError::NotFound)
}

/// Turns a duplicate active name into `409`; other errors pass through.
fn name_conflict(error: sqlx::Error) -> AppError {
    if db::is_unique_violation(&error, repository::NAME_UNIQUE_INDEX) {
        AppError::conflict("An active epic with this name already exists in this group.")
    } else {
        error.into()
    }
}
