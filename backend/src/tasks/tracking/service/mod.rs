//! Time tracking use cases.
//!
//! Anyone who can see a task logs time on it. Users start, stop and edit
//! their own time; managers (`tasks.manage`) may change anyone's. Changes
//! take the task's group lock like every task change, so they never race
//! with archiving. Starting a timer also takes the user's row lock, so one
//! user's timers change one at a time. Archived tasks take no new or edited
//! time, but a running timer can always be stopped.

mod changes;
mod mine;
mod summary;
mod timer;

pub use changes::EntryChanges;

use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{
    model::TimeEntry,
    repository::entries::{self, EntryFilter},
};
use crate::{
    error::{AppError, AppResult},
    pagination::PageRequest,
    tasks::{
        TaskService,
        model::Task,
        service::{TaskEditor, ensure_active, lock_task},
    },
    workspaces::model::Viewer,
};

#[derive(Clone)]
pub struct TimeService {
    db: PgPool,
    tasks: TaskService,
}

impl TimeService {
    pub fn new(db: PgPool, tasks: TaskService) -> Self {
        Self { db, tasks }
    }

    /// The task's entries, oldest first. `404` if the task is not visible.
    pub async fn list_for_task(
        &self,
        viewer: Viewer,
        task_id: Uuid,
        page: PageRequest,
    ) -> AppResult<Vec<TimeEntry>> {
        self.tasks.get(viewer, task_id).await?;
        let filter = EntryFilter {
            task_id: Some(task_id),
            ..EntryFilter::default()
        };
        Ok(entries::list(&self.db, Some(viewer), filter, page).await?)
    }
}

/// Locks the task's group and checks that the task takes changes (`404`, or
/// `409` when the task or its group is archived).
async fn lock_active_task(
    connection: &mut PgConnection,
    viewer: Viewer,
    task_id: Uuid,
) -> AppResult<Task> {
    let task = lock_task(connection, viewer, task_id).await?;
    ensure_active(&task)?;
    Ok(task)
}

/// The entry as it is now, under the caller's locks. `404` if it is gone.
async fn reload(connection: &mut PgConnection, id: Uuid) -> AppResult<TimeEntry> {
    entries::find(connection, id)
        .await?
        .ok_or(AppError::NotFound)
}

/// Owners change their own entries; managers change any (`403` otherwise).
fn ensure_may_change(editor: TaskEditor, entry: &TimeEntry) -> AppResult<()> {
    if entry.user_id == editor.viewer.user_id || editor.manages_tasks {
        Ok(())
    } else {
        Err(AppError::Forbidden)
    }
}
