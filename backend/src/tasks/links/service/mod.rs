//! Task link use cases.
//!
//! A link joins two tasks of one workspace (groups may differ): "blocks"
//! (the source must be done first; "blocked by" from the target) or
//! "relates to". Callers see a link only if they can see both tasks.
//! Whoever may edit a task (managers, or its assignees) links it to a task
//! they can see, and unlinks a link of either of its tasks. Changes take
//! the task's group lock and are recorded in both tasks' history.

mod changes;

use uuid::Uuid;

use super::{
    model::{LinkKind, LinkRow, TaskLink},
    repository,
};
use crate::{
    error::{AppError, AppResult},
    groups,
    pagination::PageRequest,
    tasks::TaskService,
    workspaces::model::Viewer,
};

#[derive(Clone)]
pub struct LinkService {
    db: sqlx::PgPool,
    tasks: TaskService,
}

impl LinkService {
    pub fn new(db: sqlx::PgPool, tasks: TaskService) -> Self {
        Self { db, tasks }
    }

    /// The task's links whose other task the viewer can see. `404` if the
    /// task is not visible.
    pub async fn of_task(&self, viewer: Viewer, task_id: Uuid) -> AppResult<Vec<TaskLink>> {
        self.tasks.get(viewer, task_id).await?;
        Ok(repository::of_task(&self.db, task_id, viewer.user_id, viewer.sees_all).await?)
    }

    /// Links touching the group's tasks (the timeline's dependencies when
    /// `kind` is `blocks`). `404` if the group is not visible.
    pub async fn of_group(
        &self,
        viewer: Viewer,
        group_id: Uuid,
        kind: Option<LinkKind>,
        page: PageRequest,
    ) -> AppResult<Vec<LinkRow>> {
        groups::repository::find_visible(&self.db, group_id, viewer.user_id, viewer.sees_all)
            .await?
            .ok_or(AppError::NotFound)?;
        let rows = repository::of_group(
            &self.db,
            group_id,
            kind,
            viewer.user_id,
            viewer.sees_all,
            page,
        );
        Ok(rows.await?)
    }
}
