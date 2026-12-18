//! Workspace membership: who may see and work in a workspace.

use uuid::Uuid;

use super::WorkspaceService;
use crate::{
    audit::{self, AuditAction, AuditContext, NewAuditEvent},
    error::{AppError, AppResult},
    pagination::PageRequest,
    users::{self, model::UserStatus},
    workspaces::{
        model::{Viewer, WorkspaceMember},
        repository::{self, members},
    },
};

impl WorkspaceService {
    /// Members of a workspace the viewer can see. Up to `page.fetch_limit()` rows.
    pub async fn members(
        &self,
        viewer: Viewer,
        id: Uuid,
        page: PageRequest,
    ) -> AppResult<Vec<WorkspaceMember>> {
        self.get(viewer, id).await?;
        Ok(members::list(&self.db, id, page).await?)
    }

    /// Adds an active or invited user. Adding an existing member changes nothing.
    pub async fn add_member(
        &self,
        context: AuditContext,
        id: Uuid,
        user_id: Uuid,
    ) -> AppResult<()> {
        let mut transaction = self.db.begin().await?;
        // Locking the workspace keeps a concurrent archive from slipping in between.
        let workspace = repository::find_for_update(&mut *transaction, id)
            .await?
            .ok_or(AppError::NotFound)?;
        if workspace.is_archived() {
            return Err(AppError::conflict(
                "Archived workspaces cannot get new members.",
            ));
        }
        let user = users::repository::find_by_id(&mut *transaction, user_id)
            .await?
            .ok_or(AppError::NotFound)?;
        if user.status == UserStatus::Deactivated {
            return Err(AppError::conflict(
                "Deactivated users cannot be added to a workspace.",
            ));
        }
        if !members::add(&mut *transaction, id, user_id, context.actor_id).await? {
            return Ok(());
        }
        let event = NewAuditEvent::for_workspace(context, AuditAction::WorkspaceMemberAdded, id)
            .with_target_user(user_id);
        audit::repository::record(&mut *transaction, &event).await?;
        transaction.commit().await?;

        tracing::info!(workspace_id = %id, %user_id, actor_id = ?context.actor_id, "workspace member added");
        Ok(())
    }

    /// Fails with `404` if the workspace does not exist or the user is not a member.
    pub async fn remove_member(
        &self,
        context: AuditContext,
        id: Uuid,
        user_id: Uuid,
    ) -> AppResult<()> {
        let mut transaction = self.db.begin().await?;
        repository::find_for_update(&mut *transaction, id)
            .await?
            .ok_or(AppError::NotFound)?;
        if !members::remove(&mut *transaction, id, user_id).await? {
            return Err(AppError::NotFound);
        }
        let event = NewAuditEvent::for_workspace(context, AuditAction::WorkspaceMemberRemoved, id)
            .with_target_user(user_id);
        audit::repository::record(&mut *transaction, &event).await?;
        transaction.commit().await?;

        tracing::info!(workspace_id = %id, %user_id, actor_id = ?context.actor_id, "workspace member removed");
        Ok(())
    }
}
