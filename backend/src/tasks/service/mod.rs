//! Task use cases.
//!
//! Tasks belong to a group, so the group decides access: whoever can see the
//! group (see `groups`) can read its tasks; anything else is `404`. Holders
//! of `tasks.manage` create, edit, order, assign and archive tasks of groups
//! they can see; holders of only `tasks.update_assigned` edit the fields and
//! tags of tasks assigned to them. Hard delete needs `tasks.delete`. The
//! handlers check the permission; the service checks the task.
//!
//! Every change locks the task's group row first (as status changes do), so
//! the changes of one group run one after another: task numbers, positions,
//! parents and archiving never race, and a group or workspace cannot be
//! archived halfway through a change. Tasks of an archived group or workspace
//! are read-only (`409`).

mod activity;
mod archive;
mod board;
mod create;
mod epic;
mod estimate;
mod links;
mod listing;
mod listing_fields;
mod order;
mod people;
mod update;
mod watchers;

pub use board::{Board, BoardColumn};
pub use create::CreateTask;
pub use update::UpdateTask;

use std::sync::Arc;

use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{model::Task, repository};
use crate::{
    auth::{AuthSession, Permission},
    error::{AppError, AppResult},
    groups::{self, model::LockedGroup},
    infra::storage::FileStore,
    statuses,
    workspaces::model::Viewer,
};

#[derive(Clone)]
pub struct TaskService {
    db: PgPool,
    /// Attachment contents, removed when a task is deleted for good.
    files: Arc<dyn FileStore>,
}

impl TaskService {
    pub fn new(db: PgPool, files: Arc<dyn FileStore>) -> Self {
        Self { db, files }
    }
}

/// Who is changing a task, and whether they may change any task or only the
/// ones assigned to them.
#[derive(Debug, Clone, Copy)]
pub struct TaskEditor {
    pub viewer: Viewer,
    /// Holds `tasks.manage`.
    pub manages_tasks: bool,
}

impl TaskEditor {
    pub fn of(session: &AuthSession) -> Self {
        Self {
            viewer: Viewer::of(session),
            manages_tasks: session.has_permission(Permission::TasksManage),
        }
    }

    /// Managers edit any task; everyone else only tasks assigned to them.
    pub(in crate::tasks) fn ensure_may_edit(&self, task: &Task) -> AppResult<()> {
        if self.manages_tasks || task.is_assigned_to(self.viewer.user_id) {
            Ok(())
        } else {
            Err(AppError::Forbidden)
        }
    }
}

/// Locks a group the viewer can see and checks that its tasks may change.
async fn lock_group(
    connection: &mut PgConnection,
    viewer: Viewer,
    group_id: Uuid,
) -> AppResult<LockedGroup> {
    let locked = groups::repository::lock_visible(
        &mut *connection,
        group_id,
        viewer.user_id,
        viewer.sees_all,
    )
    .await?
    .ok_or(AppError::NotFound)?;
    locked.ensure_changeable()?;
    crate::access::enforce::require_workspace(&mut *connection, viewer, locked.group.workspace_id)
        .await?;
    Ok(locked)
}

/// Locks the task's group (see [`lock_group`]) and returns the task as it is
/// under that lock.
pub(in crate::tasks) async fn lock_task(
    connection: &mut PgConnection,
    viewer: Viewer,
    id: Uuid,
) -> AppResult<Task> {
    let group_id = repository::group_of(&mut *connection, id)
        .await?
        .ok_or(AppError::NotFound)?;
    lock_group(connection, viewer, group_id).await?;
    // Re-read under the group lock; a task never moves to another group.
    let task = repository::find(connection, id)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(task)
}

pub(in crate::tasks) async fn load_visible(
    connection: &mut PgConnection,
    viewer: Viewer,
    id: Uuid,
) -> AppResult<Task> {
    let Some(task) = repository::find(&mut *connection, id).await? else {
        return Err(AppError::NotFound);
    };
    let include_manager =
        crate::access::enforce::include_manager_fields(&mut *connection, viewer, task.workspace_id)
            .await?;
    repository::find_with_visibility(&mut *connection, id, include_manager)
        .await?
        .ok_or(AppError::NotFound)
}

/// Archived tasks are read-only until restored (`409`).
pub(in crate::tasks) fn ensure_active(task: &Task) -> AppResult<()> {
    if task.is_archived() {
        return Err(AppError::conflict(
            "Archived tasks cannot be changed. Restore it first.",
        ));
    }
    Ok(())
}

/// The status must be an active status of the task's group (`422`).
async fn ensure_usable_status(
    connection: &mut PgConnection,
    group_id: Uuid,
    status_id: Uuid,
) -> AppResult<()> {
    let status = statuses::repository::find(connection, status_id)
        .await?
        .filter(|status| status.group_id == group_id)
        .ok_or_else(|| AppError::field("status_id", "must be a status of the task's group"))?;
    if status.is_archived() {
        return Err(AppError::field(
            "status_id",
            "must not be an archived status",
        ));
    }
    Ok(())
}

/// The parent must be an active task of the same group, at any depth (`422`;
/// archived parent `409`). Subtasks join their parent's sprint, so a parent in
/// a completed sprint takes no new subtasks (`409`).
async fn ensure_valid_parent(
    connection: &mut PgConnection,
    group_id: Uuid,
    parent_id: Uuid,
) -> AppResult<Task> {
    let parent = repository::find(&mut *connection, parent_id)
        .await?
        .filter(|parent| parent.group_id == group_id)
        .ok_or_else(|| AppError::field("parent_task_id", "must be a task of the same group"))?;
    if parent.is_archived() {
        return Err(AppError::conflict(
            "Archived tasks cannot get subtasks. Restore it first.",
        ));
    }
    if repository::planning::in_completed_sprint(connection, parent_id).await? {
        return Err(AppError::conflict(
            "The parent task is in a completed sprint, which takes no new work.",
        ));
    }
    Ok(parent)
}
