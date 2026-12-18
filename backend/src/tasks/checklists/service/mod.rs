//! Checklist use cases.
//!
//! Checklists belong to a task, so the task decides access: whoever can see
//! the task reads its checklists; whoever may edit the task (managers, or its
//! assignees) changes them, and the assignee of an item may also tick it off
//! or edit its text. Every change takes the task's group lock (as task
//! changes do), so positions and limits hold under concurrency, and
//! archived tasks, groups and workspaces are read-only (`409`).

mod items;

pub use items::{NewItem, UpdateItem};

use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{
    model::{Checklist, ChecklistWithItems, MAX_CHECKLISTS_PER_TASK, assemble},
    repository::{checklists, items as item_rows},
    values::ChecklistName,
};
use crate::{
    error::{AppError, AppResult},
    tasks::{
        TaskService,
        model::Task,
        service::{TaskEditor, ensure_active, lock_task},
    },
    validation::is_complete_order,
    workspaces::model::Viewer,
};

#[derive(Clone)]
pub struct ChecklistService {
    db: PgPool,
    tasks: TaskService,
}

impl ChecklistService {
    pub fn new(db: PgPool, tasks: TaskService) -> Self {
        Self { db, tasks }
    }

    /// A task's checklists with their items. `404` if the task is not visible.
    pub async fn list(&self, viewer: Viewer, task_id: Uuid) -> AppResult<Vec<ChecklistWithItems>> {
        self.tasks.get(viewer, task_id).await?;
        let mut connection = self.db.acquire().await?;
        load_all(&mut connection, task_id).await
    }

    /// Adds a checklist at the end of the task's checklists (at most 20).
    pub async fn create(
        &self,
        editor: TaskEditor,
        task_id: Uuid,
        name: ChecklistName,
    ) -> AppResult<ChecklistWithItems> {
        let mut transaction = self.db.begin().await?;
        let task = lock_editable_task(&mut transaction, editor, task_id).await?;
        if checklists::count(&mut *transaction, task.id).await? >= MAX_CHECKLISTS_PER_TASK {
            return Err(AppError::conflict("A task can have at most 20 checklists."));
        }
        let id = checklists::insert(
            &mut *transaction,
            task.id,
            name.as_str(),
            editor.viewer.actor_id(),
        )
        .await?;
        let checklist = load_one(&mut transaction, id).await?;
        transaction.commit().await?;
        Ok(checklist)
    }

    pub async fn rename(
        &self,
        editor: TaskEditor,
        id: Uuid,
        name: ChecklistName,
    ) -> AppResult<ChecklistWithItems> {
        let mut transaction = self.db.begin().await?;
        lock_checklist(&mut transaction, editor, id).await?;
        checklists::rename(&mut *transaction, id, name.as_str()).await?;
        let checklist = load_one(&mut transaction, id).await?;
        transaction.commit().await?;
        Ok(checklist)
    }

    /// Deletes the checklist with all its items.
    pub async fn delete(&self, editor: TaskEditor, id: Uuid) -> AppResult<()> {
        let mut transaction = self.db.begin().await?;
        lock_checklist(&mut transaction, editor, id).await?;
        checklists::delete(&mut *transaction, id).await?;
        transaction.commit().await?;
        Ok(())
    }

    /// Puts the task's checklists in the given order; `ids` must name every
    /// checklist of the task once (`422` otherwise).
    pub async fn reorder(
        &self,
        editor: TaskEditor,
        task_id: Uuid,
        ids: &[Uuid],
    ) -> AppResult<Vec<ChecklistWithItems>> {
        let mut transaction = self.db.begin().await?;
        let task = lock_editable_task(&mut transaction, editor, task_id).await?;
        let current: Vec<Uuid> = checklists::list(&mut *transaction, task.id)
            .await?
            .iter()
            .map(|checklist| checklist.id)
            .collect();
        if !is_complete_order(&current, ids) {
            return Err(AppError::field(
                "checklist_ids",
                "must list every checklist of the task exactly once",
            ));
        }
        checklists::reorder(&mut *transaction, task.id, ids).await?;
        let reordered = load_all(&mut transaction, task.id).await?;
        transaction.commit().await?;
        Ok(reordered)
    }
}

/// Locks the task (group lock), checks it is active and that the editor may
/// change it.
async fn lock_editable_task(
    connection: &mut PgConnection,
    editor: TaskEditor,
    task_id: Uuid,
) -> AppResult<Task> {
    let task = lock_task(connection, editor.viewer, task_id).await?;
    editor.ensure_may_edit(&task)?;
    ensure_active(&task)?;
    Ok(task)
}

/// Locks the checklist's task for an editor and returns the checklist.
async fn lock_checklist(
    connection: &mut PgConnection,
    editor: TaskEditor,
    id: Uuid,
) -> AppResult<(Task, Checklist)> {
    let task_id = checklists::find(&mut *connection, id)
        .await?
        .ok_or(AppError::NotFound)?
        .task_id;
    let task = lock_editable_task(connection, editor, task_id).await?;
    // Re-read under the lock; it may have been deleted meanwhile.
    let checklist = checklists::find(connection, id)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok((task, checklist))
}

async fn load_all(
    connection: &mut PgConnection,
    task_id: Uuid,
) -> AppResult<Vec<ChecklistWithItems>> {
    let lists = checklists::list(&mut *connection, task_id).await?;
    let items = item_rows::list_for_task(connection, task_id).await?;
    Ok(assemble(lists, items))
}

async fn load_one(connection: &mut PgConnection, id: Uuid) -> AppResult<ChecklistWithItems> {
    let task_id = checklists::find(&mut *connection, id)
        .await?
        .ok_or(AppError::NotFound)?
        .task_id;
    load_all(connection, task_id)
        .await?
        .into_iter()
        .find(|entry| entry.checklist.id == id)
        .ok_or(AppError::NotFound)
}
