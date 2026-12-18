//! Planning tasks into sprints and back to the backlog (`backlog.manage`).
//!
//! Only top-level tasks are planned; their subtasks follow (subtasks always
//! share their parent's sprint). A request moves all of its tasks or none.
//! Tasks of a completed sprint stay with it as its record, and completed
//! sprints take no new tasks.

use std::collections::HashSet;

use sqlx::PgConnection;
use uuid::Uuid;

use super::{SprintService, lock_group, lock_sprint};
use crate::{
    error::{AppError, AppResult},
    sprints::model::SprintStatus,
    tasks::repository::planning,
    workspaces::model::Viewer,
};

/// Most tasks one planning request may move.
pub const MAX_TASKS_PER_REQUEST: usize = 100;

impl SprintService {
    /// Moves top-level tasks of the sprint's group into the sprint, from the
    /// backlog or another open sprint. Tasks already in it are left as they are.
    pub async fn add_tasks(&self, viewer: Viewer, id: Uuid, task_ids: &[Uuid]) -> AppResult<()> {
        let mut transaction = self.db.begin().await?;
        let sprint = lock_sprint(&mut transaction, viewer, id).await?;
        if sprint.status == SprintStatus::Completed {
            return Err(AppError::conflict("Completed sprints take no new tasks."));
        }
        let moving = plannable(&mut transaction, sprint.group_id, task_ids, Some(id)).await?;
        move_tasks(&mut transaction, viewer, &moving, Some(id)).await?;
        transaction.commit().await?;

        tracing::info!(sprint_id = %id, actor_id = %viewer.user_id, moved = moving.len(), "tasks planned into sprint");
        Ok(())
    }

    /// Returns top-level tasks of the group from their open sprints to the
    /// backlog. Tasks already in the backlog are left as they are.
    pub async fn return_to_backlog(
        &self,
        viewer: Viewer,
        group_id: Uuid,
        task_ids: &[Uuid],
    ) -> AppResult<()> {
        let mut transaction = self.db.begin().await?;
        lock_group(&mut transaction, viewer, group_id).await?;
        let moving = plannable(&mut transaction, group_id, task_ids, None).await?;
        move_tasks(&mut transaction, viewer, &moving, None).await?;
        transaction.commit().await?;

        tracing::info!(%group_id, actor_id = %viewer.user_id, moved = moving.len(), "tasks returned to backlog");
        Ok(())
    }
}

/// Checks that every task may move to `target` and returns the ones not
/// there yet: tasks of the group (`422`), top-level (`422`), active (`409`)
/// and not in a completed sprint (`409`).
async fn plannable(
    connection: &mut PgConnection,
    group_id: Uuid,
    task_ids: &[Uuid],
    target: Option<Uuid>,
) -> AppResult<Vec<Uuid>> {
    let states = planning::states(connection, task_ids).await?;
    let found: HashSet<Uuid> = states
        .iter()
        .filter(|state| state.group_id == group_id)
        .map(|state| state.id)
        .collect();
    if task_ids.iter().any(|id| !found.contains(id)) {
        return Err(AppError::field(
            "task_ids",
            "must all be tasks of the group",
        ));
    }
    if states.iter().any(|state| state.is_subtask) {
        return Err(AppError::field(
            "task_ids",
            "must be top-level tasks; subtasks follow their parent's sprint",
        ));
    }
    if states.iter().any(|state| state.is_archived) {
        return Err(AppError::conflict(
            "Archived tasks cannot be planned. Restore them first.",
        ));
    }
    if states.iter().any(|state| state.in_completed_sprint) {
        return Err(AppError::conflict(
            "Tasks of a completed sprint stay with it as its record.",
        ));
    }
    Ok(states
        .into_iter()
        .filter(|state| state.sprint_id != target)
        .map(|state| state.id)
        .collect())
}

/// Records the moves in each task's history, then moves the tasks.
async fn move_tasks(
    connection: &mut PgConnection,
    viewer: Viewer,
    task_ids: &[Uuid],
    target: Option<Uuid>,
) -> AppResult<()> {
    planning::record_sprint_moves(
        &mut *connection,
        task_ids,
        target,
        viewer.actor_id(),
        viewer.automation_id,
        viewer.chain_depth,
    )
    .await?;
    planning::move_top_level(connection, task_ids, target).await?;
    Ok(())
}
