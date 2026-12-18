//! Reordering a group's board.

use std::collections::HashSet;

use uuid::Uuid;

use super::{StatusService, lock_group};
use crate::{
    error::{AppError, AppResult},
    statuses::{model::Status, repository},
    workspaces::model::Viewer,
};

impl StatusService {
    /// Puts the group's active statuses in the given order. `order` must list
    /// every active status of the group exactly once. Archived statuses keep
    /// their relative order after the active ones. Returns the active statuses.
    pub async fn reorder(
        &self,
        viewer: Viewer,
        group_id: Uuid,
        order: &[Uuid],
    ) -> AppResult<Vec<Status>> {
        let mut transaction = self.db.begin().await?;
        lock_group(&mut transaction, viewer, group_id).await?;
        let active = repository::order::active_ids(&mut *transaction, group_id).await?;
        if !is_permutation(order, &active) {
            return Err(AppError::field(
                "status_ids",
                "must list every active status of the group exactly once",
            ));
        }
        repository::order::reorder(&mut *transaction, group_id, order).await?;
        let statuses = repository::list(&mut *transaction, group_id, false).await?;
        transaction.commit().await?;
        self.forget(group_id).await;

        tracing::info!(%group_id, actor_id = %viewer.user_id, "statuses reordered");
        Ok(statuses)
    }
}

/// True when `order` holds exactly the ids of `expected`, each once.
fn is_permutation(order: &[Uuid], expected: &[Uuid]) -> bool {
    let requested: HashSet<&Uuid> = order.iter().collect();
    requested.len() == order.len()
        && order.len() == expected.len()
        && expected.iter().all(|id| requested.contains(id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_order_must_name_every_active_status_once() {
        let [first, second, third] = [Uuid::now_v7(), Uuid::now_v7(), Uuid::now_v7()];
        let expected = [first, second, third];
        assert!(is_permutation(&[third, first, second], &expected));
        assert!(!is_permutation(&[third, first], &expected));
        assert!(!is_permutation(&[third, first, first], &expected));
        assert!(!is_permutation(
            &[third, first, second, Uuid::now_v7()],
            &expected
        ));
        assert!(!is_permutation(&[third, first, Uuid::now_v7()], &expected));
    }
}
