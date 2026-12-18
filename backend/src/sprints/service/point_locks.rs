//! Hiding a sprint's story points from chosen people (`sprints.manage`).
//!
//! The column stays for them; only its values are hidden. A lock belongs to
//! whoever set it: only they can change who it hides from or remove it
//! (`403` for anyone else). The locker never hides the points from themselves.

use sqlx::PgConnection;
use uuid::Uuid;

use super::{SprintService, lock_sprint, reload};
use crate::{
    error::{AppError, AppResult},
    sprints::{
        model::{PointLock, Sprint},
        repository::point_locks,
    },
    workspaces::{self, model::Viewer},
};

/// The most people one lock can hide the points from.
pub const MAX_HIDDEN_FROM: usize = 500;

impl SprintService {
    /// Hides the sprint's points from `hidden_from` (replacing the previous
    /// list). Duplicates and the caller are left out; an empty list is `422`.
    pub async fn lock_points(
        &self,
        viewer: Viewer,
        id: Uuid,
        hidden_from: Vec<Uuid>,
    ) -> AppResult<Sprint> {
        let people = clean_people(viewer, hidden_from)?;

        let mut transaction = self.db.begin().await?;
        lock_sprint(&mut transaction, viewer, id).await?;
        ensure_known(&mut transaction, &people).await?;
        if !point_locks::upsert(&mut *transaction, id, viewer.user_id, &people).await? {
            return Err(AppError::Forbidden);
        }
        let sprint = reload(&mut transaction, id).await?;
        transaction.commit().await?;

        tracing::info!(sprint_id = %id, actor_id = %viewer.user_id, hidden = people.len(), "sprint points locked");
        Ok(sprint)
    }

    /// Shows the sprint's points to everyone again. Only the locker can;
    /// a sprint without a lock is returned unchanged.
    pub async fn unlock_points(&self, viewer: Viewer, id: Uuid) -> AppResult<Sprint> {
        let mut transaction = self.db.begin().await?;
        let current = lock_sprint(&mut transaction, viewer, id).await?;
        let Some(lock) = current.point_lock.as_ref() else {
            return Ok(current);
        };
        if lock.locked_by != viewer.user_id {
            return Err(AppError::Forbidden);
        }
        point_locks::delete(&mut *transaction, id).await?;
        let sprint = reload(&mut transaction, id).await?;
        transaction.commit().await?;

        tracing::info!(sprint_id = %id, actor_id = %viewer.user_id, "sprint points unlocked");
        Ok(sprint)
    }

    /// The lock of a space's backlog, if any. `404` if the viewer cannot see the space.
    pub async fn backlog_point_lock(
        &self,
        viewer: Viewer,
        workspace_id: Uuid,
    ) -> AppResult<Option<PointLock>> {
        workspaces::repository::find_visible(
            &self.db,
            workspace_id,
            viewer.user_id,
            viewer.sees_all,
        )
        .await?
        .ok_or(AppError::NotFound)?;
        Ok(point_locks::find_backlog(&self.db, workspace_id).await?)
    }

    /// Like [`Self::lock_points`], for the tasks of a space's backlog.
    pub async fn lock_backlog_points(
        &self,
        viewer: Viewer,
        workspace_id: Uuid,
        hidden_from: Vec<Uuid>,
    ) -> AppResult<Option<PointLock>> {
        let people = clean_people(viewer, hidden_from)?;
        let mut transaction = self.db.begin().await?;
        lock_workspace(&mut transaction, viewer, workspace_id).await?;
        ensure_known(&mut transaction, &people).await?;
        if !point_locks::upsert_backlog(&mut *transaction, workspace_id, viewer.user_id, &people)
            .await?
        {
            return Err(AppError::Forbidden);
        }
        let lock = point_locks::find_backlog(&mut *transaction, workspace_id).await?;
        transaction.commit().await?;

        tracing::info!(%workspace_id, actor_id = %viewer.user_id, hidden = people.len(), "backlog points locked");
        Ok(lock)
    }

    /// Like [`Self::unlock_points`], for a space's backlog.
    pub async fn unlock_backlog_points(&self, viewer: Viewer, workspace_id: Uuid) -> AppResult<()> {
        let mut transaction = self.db.begin().await?;
        lock_workspace(&mut transaction, viewer, workspace_id).await?;
        let Some(lock) = point_locks::find_backlog(&mut *transaction, workspace_id).await? else {
            return Ok(());
        };
        if lock.locked_by != viewer.user_id {
            return Err(AppError::Forbidden);
        }
        point_locks::delete_backlog(&mut *transaction, workspace_id).await?;
        transaction.commit().await?;

        tracing::info!(%workspace_id, actor_id = %viewer.user_id, "backlog points unlocked");
        Ok(())
    }
}

/// Duplicates and the caller left out; at least one and at most
/// [`MAX_HIDDEN_FROM`] people remain (`422` otherwise).
fn clean_people(viewer: Viewer, hidden_from: Vec<Uuid>) -> AppResult<Vec<Uuid>> {
    let mut people: Vec<Uuid> = Vec::with_capacity(hidden_from.len());
    for user_id in hidden_from {
        if user_id != viewer.user_id && !people.contains(&user_id) {
            people.push(user_id);
        }
    }
    if people.is_empty() {
        return Err(AppError::field(
            "hidden_from",
            "must name at least one person other than you",
        ));
    }
    if people.len() > MAX_HIDDEN_FROM {
        return Err(AppError::field(
            "hidden_from",
            format!("can name at most {MAX_HIDDEN_FROM} people"),
        ));
    }
    Ok(people)
}

/// Every id must be an existing user (`422`).
async fn ensure_known(connection: &mut PgConnection, people: &[Uuid]) -> AppResult<()> {
    let known = point_locks::count_users(&mut *connection, people).await?;
    if usize::try_from(known).unwrap_or(0) != people.len() {
        return Err(AppError::field("hidden_from", "contains an unknown user"));
    }
    Ok(())
}

/// A visible, non-archived space, share-locked so it is not archived meanwhile.
async fn lock_workspace(
    connection: &mut PgConnection,
    viewer: Viewer,
    workspace_id: Uuid,
) -> AppResult<()> {
    let workspace = workspaces::repository::lock_visible_shared(
        &mut *connection,
        workspace_id,
        viewer.user_id,
        viewer.sees_all,
    )
    .await?
    .ok_or(AppError::NotFound)?;
    if workspace.is_archived() {
        return Err(AppError::conflict(
            "Archived workspaces cannot be changed. Restore it first.",
        ));
    }
    Ok(())
}
