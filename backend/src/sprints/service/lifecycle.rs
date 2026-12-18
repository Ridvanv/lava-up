//! Starting and completing sprints (`sprints.manage`).
//!
//! A sprint goes `planned` → `active` → `completed`. Completing moves the
//! sprint's unfinished work out: every top-level, non-archived task whose
//! status category is `not_started` or `active` goes to the backlog or to a
//! planned or active sprint of the same group, and its subtasks follow
//! (subtasks always share their parent's sprint). Finished tasks (status
//! category `completed` or `cancelled`) stay as the sprint's record, with
//! their subtasks, and so do archived tasks.

use uuid::Uuid;

use super::{SprintService, lock_sprint, reload};
use crate::{
    error::{AppError, AppResult},
    sprints::{
        model::{Sprint, SprintStatus},
        repository,
    },
    tasks::repository::planning,
    workspaces::model::Viewer,
};

impl SprintService {
    /// Starts a planned sprint. Other sprints of the group may be active
    /// already. Starting an active sprint changes nothing.
    pub async fn start(&self, viewer: Viewer, id: Uuid) -> AppResult<Sprint> {
        let mut transaction = self.db.begin().await?;
        let current = lock_sprint(&mut transaction, viewer, id).await?;
        match current.status {
            SprintStatus::Active => return Ok(current),
            SprintStatus::Completed => {
                return Err(AppError::conflict(
                    "Completed sprints cannot be started again.",
                ));
            }
            SprintStatus::Planned => {}
        }
        repository::start(&mut *transaction, id).await?;
        let sprint = reload(&mut transaction, id).await?;
        transaction.commit().await?;

        tracing::info!(sprint_id = %id, actor_id = %viewer.user_id, "sprint started");
        Ok(sprint)
    }

    /// Completes an active sprint and moves its unfinished tasks to
    /// `move_to_sprint_id` (a planned or active sprint of the same group) or,
    /// when `None`, to the backlog.
    pub async fn complete(
        &self,
        viewer: Viewer,
        id: Uuid,
        move_to_sprint_id: Option<Uuid>,
    ) -> AppResult<Sprint> {
        let mut transaction = self.db.begin().await?;
        let current = lock_sprint(&mut transaction, viewer, id).await?;
        match current.status {
            SprintStatus::Planned => {
                return Err(AppError::conflict(
                    "Only active sprints can be completed. Start it first.",
                ));
            }
            SprintStatus::Completed => {
                return Err(AppError::conflict("The sprint is already completed."));
            }
            SprintStatus::Active => {}
        }
        if let Some(target_id) = move_to_sprint_id {
            let target = repository::find(&mut *transaction, target_id).await?;
            let valid = target.is_some_and(|target| {
                target.id != id && target.group_id == current.group_id && target.status.is_open()
            });
            if !valid {
                return Err(AppError::field(
                    "move_to_sprint_id",
                    "must be another planned or active sprint of the same group",
                ));
            }
        }

        let unfinished = planning::unfinished_top_level(&mut *transaction, id).await?;
        repository::record_completion(
            &mut *transaction,
            id,
            &unfinished,
            move_to_sprint_id,
            viewer.user_id,
        )
        .await?;
        let moved = planning::record_sprint_moves(
            &mut *transaction,
            &unfinished,
            move_to_sprint_id,
            viewer.actor_id(),
            viewer.automation_id,
            viewer.chain_depth,
        )
        .await?;
        planning::move_top_level(&mut *transaction, &unfinished, move_to_sprint_id).await?;
        repository::complete(&mut *transaction, id).await?;
        let sprint = reload(&mut transaction, id).await?;
        transaction.commit().await?;

        tracing::info!(sprint_id = %id, actor_id = %viewer.user_id, moved_tasks = moved, "sprint completed");
        Ok(sprint)
    }
}
