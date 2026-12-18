//! Editing a task: its fields, its status and its parent.

use sqlx::PgConnection;
use time::Date;
use uuid::Uuid;

use super::{
    TaskEditor, TaskService, activity::activity_of, ensure_active, ensure_usable_status,
    ensure_valid_parent, estimate::ensure_on_scale, lock_task,
};
use crate::{
    error::{AppError, AppResult},
    tasks::{
        model::{Task, TaskKind, TaskPriority},
        recurrence,
        repository::{self, FieldChanges, activity, order},
        values::{TaskDescription, TaskTitle},
    },
};

/// `None` leaves a field unchanged; `Some(None)` clears it.
/// `parent_task_id: Some(None)` makes a subtask a top-level task.
pub struct UpdateTask {
    pub title: Option<TaskTitle>,
    pub description: Option<Option<TaskDescription>>,
    pub status_id: Option<Uuid>,
    pub kind: Option<TaskKind>,
    pub priority: Option<Option<TaskPriority>>,
    /// Must be on the workspace's point scale.
    pub story_points: Option<Option<i32>>,
    pub start_date: Option<Option<Date>>,
    pub due_date: Option<Option<Date>>,
    pub parent_task_id: Option<Option<Uuid>>,
    /// What the editor did; required when moving into a status that asks for one.
    pub work_note: Option<String>,
}

impl TaskService {
    /// Applies the changes that differ from the task. Managers may change
    /// anything; assignees everything but the parent. Status, priority, date
    /// and parent changes are recorded as activity.
    pub async fn update(
        &self,
        editor: TaskEditor,
        id: Uuid,
        command: UpdateTask,
    ) -> AppResult<Task> {
        let mut transaction = self.db.begin().await?;
        let current = lock_task(&mut transaction, editor.viewer, id).await?;
        editor.ensure_may_edit(&current)?;
        ensure_active(&current)?;

        let changes = FieldChanges {
            title: command
                .title
                .as_ref()
                .map(TaskTitle::as_str)
                .filter(|title| *title != current.title),
            description: command
                .description
                .as_ref()
                .map(|description| description.as_ref().map(TaskDescription::as_str))
                .filter(|description| *description != current.description.as_deref()),
            status_id: command
                .status_id
                .filter(|status| *status != current.status_id),
            kind: command.kind.filter(|kind| *kind != current.kind),
            priority: command
                .priority
                .filter(|priority| *priority != current.priority),
            story_points: command
                .story_points
                .filter(|points| *points != current.story_points),
            start_date: command
                .start_date
                .filter(|date| *date != current.start_date),
            due_date: command.due_date.filter(|date| *date != current.due_date),
        };
        let new_parent = command
            .parent_task_id
            .filter(|parent| *parent != current.parent_task_id);
        if new_parent.is_some() && !editor.manages_tasks {
            return Err(AppError::Forbidden);
        }
        let start = changes.start_date.unwrap_or(current.start_date);
        let due = changes.due_date.unwrap_or(current.due_date);
        if let (Some(start), Some(due)) = (start, due)
            && start > due
        {
            return Err(AppError::field(
                "due_date",
                "must be on or after start_date",
            ));
        }
        if let Some(Some(points)) = changes.story_points {
            ensure_on_scale(&mut transaction, current.workspace_id, points).await?;
        }
        if let Some(status_id) = changes.status_id {
            ensure_usable_status(&mut transaction, current.group_id, status_id).await?;
        }
        let note_status = changes.status_id.unwrap_or(current.status_id);
        let note_status = crate::statuses::repository::find(&mut *transaction, note_status)
            .await?
            .ok_or(AppError::NotFound)?;
        if changes.status_id.is_some()
            && note_status.requires_note
            && command.work_note.is_none()
            && !editor.viewer.is_system()
        {
            return Err(AppError::field(
                "work_note",
                "this status needs a note on what you did",
            ));
        }

        let fields_change = changes.title.is_some()
            || changes.description.is_some()
            || changes.status_id.is_some()
            || changes.kind.is_some()
            || changes.priority.is_some()
            || changes.story_points.is_some()
            || changes.start_date.is_some()
            || changes.due_date.is_some();
        if let Some(note) = command.work_note.as_deref() {
            crate::tasks::work_notes::repository::insert(
                &mut *transaction,
                id,
                note_status.id,
                &note_status.name,
                editor.viewer.actor_id(),
                note,
            )
            .await?;
        }
        if !fields_change && new_parent.is_none() {
            if command.work_note.is_some() {
                let task = super::load_visible(&mut transaction, editor.viewer, id).await?;
                transaction.commit().await?;
                return Ok(task);
            }
            return Ok(current);
        }
        if fields_change {
            repository::update(&mut *transaction, id, &changes).await?;
        }
        if let Some(status_id) = changes.status_id {
            recurrence::service::after_status_change(&mut transaction, id, status_id).await?;
        }
        if let Some(parent) = new_parent {
            move_to_parent(&mut transaction, &current, parent).await?;
        }
        for entry in activity_of(&current, &changes, new_parent) {
            activity::record(
                &mut *transaction,
                id,
                editor.viewer.actor_id(),
                &entry.for_actor(editor.viewer),
            )
            .await?;
        }
        let task = super::load_visible(&mut transaction, editor.viewer, id).await?;
        transaction.commit().await?;
        Ok(task)
    }
}

/// Makes the task a subtask of `parent` (or top-level for `None`), at the end
/// of its new siblings.
async fn move_to_parent(
    connection: &mut PgConnection,
    task: &Task,
    parent: Option<Uuid>,
) -> AppResult<()> {
    if let Some(parent_id) = parent {
        // The database refuses cycles too (`tasks_no_cycle`); this gives a
        // clear field error first.
        if repository::is_in_subtree(&mut *connection, task.id, parent_id).await? {
            return Err(AppError::field(
                "parent_task_id",
                "must not be the task itself or one of its subtasks",
            ));
        }
        let parent = ensure_valid_parent(&mut *connection, task.group_id, parent_id).await?;
        // Subtasks take their parent's sprint; a task of a completed sprint
        // stays with it as its record.
        if parent.sprint_id != task.sprint_id
            && repository::planning::in_completed_sprint(&mut *connection, task.id).await?
        {
            return Err(AppError::conflict(
                "Tasks of a completed sprint stay with it as its record.",
            ));
        }
    }
    let position = order::end_position(&mut *connection, task.group_id, parent).await?;
    repository::set_parent(connection, task.id, parent, position).await?;
    Ok(())
}
