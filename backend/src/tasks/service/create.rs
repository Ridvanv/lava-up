//! Creating tasks and subtasks (`tasks.manage`).

use serde_json::json;
use time::Date;
use uuid::Uuid;

use super::{
    TaskService, ensure_usable_status, ensure_valid_parent, estimate::ensure_on_scale, lock_group,
};
use crate::{
    error::AppResult,
    statuses,
    tasks::{
        model::{ActivityKind, NewActivity, Task, TaskKind, TaskPriority},
        repository::{self, NewTask, activity, order, watchers},
        values::{TaskDescription, TaskTitle},
    },
    workspaces::model::Viewer,
};

pub struct CreateTask {
    pub title: TaskTitle,
    pub description: Option<TaskDescription>,
    pub kind: TaskKind,
    /// Makes the new task a subtask of this task.
    pub parent_task_id: Option<Uuid>,
    /// `None` for the group's default status.
    pub status_id: Option<Uuid>,
    pub priority: Option<TaskPriority>,
    /// Must be on the workspace's point scale.
    pub story_points: Option<i32>,
    pub start_date: Option<Date>,
    pub due_date: Option<Date>,
}

impl TaskService {
    /// Creates a task (or, with a parent, a subtask) at the end of its
    /// siblings, with the group's next key number.
    pub async fn create(
        &self,
        viewer: Viewer,
        group_id: Uuid,
        command: CreateTask,
    ) -> AppResult<Task> {
        let mut transaction = self.db.begin().await?;
        let group = lock_group(&mut transaction, viewer, group_id).await?;
        if let Some(parent_id) = command.parent_task_id {
            ensure_valid_parent(&mut transaction, group_id, parent_id).await?;
        }
        let status_id = match command.status_id {
            Some(status_id) => {
                ensure_usable_status(&mut transaction, group_id, status_id).await?;
                status_id
            }
            None => statuses::repository::default_of(&mut *transaction, group_id).await?,
        };
        if let Some(points) = command.story_points {
            ensure_on_scale(&mut transaction, group.group.workspace_id, points).await?;
        }
        let number = repository::next_number(&mut *transaction, group_id).await?;
        let position =
            order::end_position(&mut *transaction, group_id, command.parent_task_id).await?;
        let new_task = NewTask {
            group_id,
            workspace_id: group.group.workspace_id,
            number,
            parent_task_id: command.parent_task_id,
            title: command.title.as_str(),
            description: command.description.as_ref().map(TaskDescription::as_str),
            kind: command.kind,
            status_id,
            priority: command.priority,
            story_points: command.story_points,
            start_date: command.start_date,
            due_date: command.due_date,
            position,
            created_by: viewer.actor_id(),
        };
        let id = repository::insert(&mut *transaction, &new_task).await?;
        let created = NewActivity::new(
            ActivityKind::Created,
            json!({ "parent_task_id": command.parent_task_id }),
        )
        .for_actor(viewer);
        activity::record(&mut *transaction, id, viewer.actor_id(), &created).await?;
        watchers::add_if_member(&mut *transaction, id, group_id, viewer.user_id).await?;
        let task = super::load_visible(&mut transaction, viewer, id).await?;
        transaction.commit().await?;

        tracing::info!(task_id = %id, %group_id, actor_id = %viewer.user_id, "task created");
        Ok(task)
    }
}
