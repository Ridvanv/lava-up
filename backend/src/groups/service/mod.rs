//! Group use cases.
//!
//! Every operation takes a [`Viewer`], so visibility is decided in one place:
//! admins see every group; everyone else only the non-archived groups (of
//! non-archived workspaces) they belong to. Changes additionally need
//! `groups.manage`, checked by the handlers. An invisible group is reported as
//! `NotFound`, never `Forbidden`, so its existence is not revealed.

mod groups;
mod members;
mod tags;
mod teams;

pub use groups::{CreateGroup, UpdateGroup};

use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{
    model::{Group, LockedGroup},
    repository,
};
use crate::{
    db,
    error::{AppError, AppResult},
    pagination::PageRequest,
    workspaces::{self, model::Viewer},
};

#[derive(Clone)]
pub struct GroupService {
    db: PgPool,
}

impl GroupService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    /// The group overview of a workspace: up to `page.fetch_limit()` groups the
    /// viewer can see, with member counts. `404` if the workspace is not
    /// visible. `archived` only has an effect for viewers who see everything;
    /// `tag_id` keeps only groups carrying that tag.
    pub async fn list(
        &self,
        viewer: Viewer,
        workspace_id: Uuid,
        archived: bool,
        tag_id: Option<Uuid>,
        page: PageRequest,
    ) -> AppResult<Vec<Group>> {
        workspaces::repository::find_visible(
            &self.db,
            workspace_id,
            viewer.user_id,
            viewer.sees_all,
        )
        .await?
        .ok_or(AppError::NotFound)?;
        Ok(repository::list_visible(
            &self.db,
            workspace_id,
            viewer.user_id,
            viewer.sees_all,
            archived,
            tag_id,
            page,
        )
        .await?)
    }

    /// One group. Later modules (statuses, sprints, tasks) use this as their
    /// group access check.
    pub async fn get(&self, viewer: Viewer, id: Uuid) -> AppResult<Group> {
        repository::find_visible(&self.db, id, viewer.user_id, viewer.sees_all)
            .await?
            .ok_or(AppError::NotFound)
    }
}

/// Locks a group the viewer can see, for a change. `404` if it is not visible.
async fn lock(connection: &mut PgConnection, viewer: Viewer, id: Uuid) -> AppResult<LockedGroup> {
    let locked = repository::lock_visible(&mut *connection, id, viewer.user_id, viewer.sees_all)
        .await?
        .ok_or(AppError::NotFound)?;
    crate::access::enforce::require_workspace(&mut *connection, viewer, locked.group.workspace_id)
        .await?;
    Ok(locked)
}

/// Turns a duplicate active name or a used key into `409`; other errors pass
/// through.
fn name_conflict(error: sqlx::Error) -> AppError {
    if db::is_unique_violation(&error, repository::NAME_UNIQUE_INDEX) {
        AppError::conflict("A group with this name already exists in this workspace.")
    } else if db::is_unique_violation(&error, repository::KEY_UNIQUE_INDEX) {
        AppError::conflict("This key is or was used by another group in this workspace.")
    } else {
        error.into()
    }
}
