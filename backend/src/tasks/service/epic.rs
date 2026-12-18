//! Putting a task into an epic (`backlog.manage`).

use uuid::Uuid;

use super::{TaskService, ensure_active, lock_task};
use crate::{
    error::{AppError, AppResult},
    tasks::{
        model::Task,
        repository::planning::{self, EpicAvailability},
    },
    workspaces::model::Viewer,
};

impl TaskService {
    /// Puts a top-level task into an active epic of its group, or takes it
    /// out with `None`; its subtasks follow (they always share their
    /// parent's epic). Setting the epic it already has changes nothing.
    pub async fn set_epic(
        &self,
        viewer: Viewer,
        id: Uuid,
        epic_id: Option<Uuid>,
    ) -> AppResult<Task> {
        let mut transaction = self.db.begin().await?;
        let current = lock_task(&mut transaction, viewer, id).await?;
        ensure_active(&current)?;
        if current.parent_task_id.is_some() {
            return Err(AppError::field(
                "epic_id",
                "subtasks follow their parent's epic; set it on the top-level task",
            ));
        }
        if current.epic_id == epic_id {
            return Ok(current);
        }
        if let Some(epic_id) = epic_id {
            match planning::epic_availability(&mut *transaction, current.group_id, epic_id).await? {
                EpicAvailability::Open => {}
                EpicAvailability::Archived => {
                    return Err(AppError::conflict("Archived epics take no new tasks."));
                }
                EpicAvailability::Missing => {
                    return Err(AppError::field(
                        "epic_id",
                        "must be an epic of the task's group",
                    ));
                }
            }
        }
        planning::set_epic(
            &mut *transaction,
            id,
            epic_id,
            viewer.actor_id(),
            viewer.automation_id,
            viewer.chain_depth,
        )
        .await?;
        let task = super::load_visible(&mut transaction, viewer, id).await?;
        transaction.commit().await?;
        Ok(task)
    }
}
