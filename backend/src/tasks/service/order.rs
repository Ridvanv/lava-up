//! Manual task order among siblings (`tasks.manage`).

use uuid::Uuid;

use super::{TaskService, ensure_active, lock_task};
use crate::{
    error::{AppError, AppResult},
    tasks::{
        model::Task,
        repository::{self, order},
    },
    workspaces::model::Viewer,
};

impl TaskService {
    /// Moves the task directly after `after` (a sibling: a top-level task of
    /// the same group, or a subtask of the same parent), or to the first
    /// place when `after` is `None`. Usually rewrites only this task's
    /// position; renumbers the siblings when no gap is left.
    pub async fn move_after(
        &self,
        viewer: Viewer,
        id: Uuid,
        after: Option<Uuid>,
    ) -> AppResult<Task> {
        let mut transaction = self.db.begin().await?;
        let current = lock_task(&mut transaction, viewer, id).await?;
        ensure_active(&current)?;
        if let Some(after_id) = after {
            let is_sibling = after_id != id
                && repository::find(&mut *transaction, after_id)
                    .await?
                    .is_some_and(|anchor| {
                        anchor.group_id == current.group_id
                            && anchor.parent_task_id == current.parent_task_id
                    });
            if !is_sibling {
                return Err(AppError::field(
                    "after_id",
                    "must be another task with the same parent in the same group",
                ));
            }
        }

        let (group_id, parent_id) = (current.group_id, current.parent_task_id);
        let mut position = None;
        for _attempt in 0..2 {
            let (lower, upper) =
                order::slot(&mut *transaction, group_id, parent_id, id, after).await?;
            position = position_between(lower.unwrap_or(0), upper);
            if position.is_some() {
                break;
            }
            order::renumber(&mut *transaction, group_id, parent_id, id).await?;
        }
        let position = position.ok_or_else(|| {
            AppError::Internal(anyhow::anyhow!("no task position free after renumbering"))
        })?;
        order::set_position(&mut *transaction, id, position).await?;
        let task = super::load_visible(&mut transaction, viewer, id).await?;
        transaction.commit().await?;
        Ok(task)
    }
}

/// A position strictly between `lower` and `upper` (or after `lower` when
/// there is no upper neighbour); `None` when no integer is free between them.
fn position_between(lower: i64, upper: Option<i64>) -> Option<i64> {
    match upper {
        None => lower.checked_add(order::POSITION_GAP),
        Some(upper) if upper - lower >= 2 => Some(lower + (upper - lower) / 2),
        Some(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positions_take_the_midpoint_or_extend_the_end() {
        assert_eq!(position_between(0, None), Some(1024));
        assert_eq!(position_between(1024, Some(2048)), Some(1536));
        assert_eq!(position_between(0, Some(1024)), Some(512));
        assert_eq!(position_between(5, Some(7)), Some(6));
        assert_eq!(position_between(5, Some(6)), None);
        assert_eq!(position_between(5, Some(5)), None);
    }
}
