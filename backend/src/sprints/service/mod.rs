//! Sprint use cases.
//!
//! Sprints belong to a group, so the group decides access: whoever can see
//! the group (see `groups`) can read its sprints; anything else is `404`.
//! Holders of `sprints.manage` (Admin, Project Manager) create, edit, start
//! and complete sprints of groups they can see (checked by the handlers).
//!
//! Every change locks the group row first, the same lock task changes take,
//! so completing a sprint and moving its unfinished tasks never races with
//! a task change in the group. Sprints of an archived group or workspace are
//! read-only (`409`); completed sprints are read-only too.

mod lifecycle;
mod manage;
mod planning;
mod point_locks;

pub use manage::{CreateSprint, UpdateSprint};
pub use planning::MAX_TASKS_PER_REQUEST;
pub use point_locks::MAX_HIDDEN_FROM;

use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{
    model::{Sprint, SprintStatus},
    repository,
};
use crate::{
    db,
    error::{AppError, AppResult},
    groups,
    pagination::PageRequest,
    users::{self, model::UserStatus},
    workspaces::model::Viewer,
};

const INVALID_LEAD: &str = "must be an active member of the sprint's group";

#[derive(Clone)]
pub struct SprintService {
    db: PgPool,
}

impl SprintService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    /// A group's sprints in creation order, optionally only one status.
    /// `404` if the viewer cannot see the group.
    pub async fn list(
        &self,
        viewer: Viewer,
        group_id: Uuid,
        status: Option<SprintStatus>,
        page: PageRequest,
    ) -> AppResult<Vec<Sprint>> {
        groups::repository::find_visible(&self.db, group_id, viewer.user_id, viewer.sees_all)
            .await?
            .ok_or(AppError::NotFound)?;
        Ok(repository::list(&self.db, group_id, status, page).await?)
    }

    /// One sprint. `404` if it does not exist or its group is not visible.
    pub async fn get(&self, viewer: Viewer, id: Uuid) -> AppResult<Sprint> {
        let sprint = repository::find(&self.db, id)
            .await?
            .ok_or(AppError::NotFound)?;
        groups::repository::find_visible(
            &self.db,
            sprint.group_id,
            viewer.user_id,
            viewer.sees_all,
        )
        .await?
        .ok_or(AppError::NotFound)?;
        Ok(sprint)
    }
}

/// Locks a group the viewer can see and checks that its sprints may change.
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

/// Locks the sprint's group (see [`lock_group`]) and returns the sprint as it
/// is under that lock.
async fn lock_sprint(connection: &mut PgConnection, viewer: Viewer, id: Uuid) -> AppResult<Sprint> {
    let group_id = repository::find(&mut *connection, id)
        .await?
        .ok_or(AppError::NotFound)?
        .group_id;
    lock_group(connection, viewer, group_id).await?;
    // Re-read under the group lock; a sprint never moves to another group.
    reload(connection, id).await
}

async fn reload(connection: &mut PgConnection, id: Uuid) -> AppResult<Sprint> {
    repository::find(connection, id)
        .await?
        .ok_or(AppError::NotFound)
}

/// The lead must exist and not be deactivated (`422`). Membership of the
/// group is checked by the write itself (see [`write_error`]).
async fn ensure_active_user(connection: &mut PgConnection, lead_id: Uuid) -> AppResult<()> {
    match users::repository::find_by_id(connection, lead_id).await? {
        Some(user) if user.status != UserStatus::Deactivated => Ok(()),
        _ => Err(AppError::field("lead_id", INVALID_LEAD)),
    }
}

/// Turns a duplicate name into `409` and a lead outside the group into
/// `422`; other errors pass through.
fn write_error(error: sqlx::Error) -> AppError {
    if db::is_unique_violation(&error, repository::NAME_UNIQUE_INDEX) {
        AppError::conflict("A sprint with this name already exists in this group.")
    } else if db::is_foreign_key_violation(&error, repository::LEAD_GROUP_MEMBER_FOREIGN_KEY) {
        AppError::field("lead_id", INVALID_LEAD)
    } else {
        error.into()
    }
}
