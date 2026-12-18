//! Teams on a group: while a team is on it, the team's people are its members (kept in step by
//! the database, see migration 0016).

use uuid::Uuid;

use super::{GroupService, lock};
use crate::{
    audit::AuditContext,
    error::{AppError, AppResult},
    groups::repository::teams,
    teams::{dto::TeamResponse, repository as team_repository, service as team_service},
    workspaces::model::Viewer,
};

impl GroupService {
    /// The teams on a group the viewer can see, by name.
    pub async fn teams(&self, viewer: Viewer, id: Uuid) -> AppResult<Vec<TeamResponse>> {
        self.get(viewer, id).await?;
        let ids = teams::ids(&self.db, id).await?;
        team_service::list(&self.db, Some(&ids)).await
    }

    /// Puts a team on the group: its people who belong to the group's workspace join it now, and
    /// whoever joins the team later too. No-op if it already is on it.
    pub async fn add_team(
        &self,
        viewer: Viewer,
        context: AuditContext,
        id: Uuid,
        team_id: Uuid,
    ) -> AppResult<()> {
        let mut transaction = self.db.begin().await?;
        let locked = lock(&mut transaction, viewer, id).await?;
        locked.ensure_changeable()?;
        if !team_repository::exists(&mut *transaction, team_id).await? {
            return Err(AppError::NotFound);
        }
        let workspace_id = locked.group.workspace_id;
        teams::link(
            &mut *transaction,
            id,
            workspace_id,
            team_id,
            context.actor_id,
        )
        .await?;
        transaction.commit().await?;
        tracing::info!(group_id = %id, %team_id, actor_id = ?context.actor_id, "team added to group");
        Ok(())
    }

    /// Takes a team off the group; people only in through it leave the group (and its tasks).
    pub async fn remove_team(
        &self,
        viewer: Viewer,
        context: AuditContext,
        id: Uuid,
        team_id: Uuid,
    ) -> AppResult<()> {
        let mut transaction = self.db.begin().await?;
        let locked = lock(&mut transaction, viewer, id).await?;
        locked.ensure_changeable()?;
        if !teams::unlink(&mut *transaction, id, team_id).await? {
            return Err(AppError::NotFound);
        }
        transaction.commit().await?;
        tracing::info!(group_id = %id, %team_id, actor_id = ?context.actor_id, "team removed from group");
        Ok(())
    }
}
