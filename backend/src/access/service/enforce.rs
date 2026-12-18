//! Checks called after a resource has been resolved, before it is served.

use uuid::Uuid;

use crate::{
    access::{model::Feature, permission, repository},
    auth::AuthSession,
    error::{AppError, AppResult},
    users::model::Role,
    workspaces::model::Viewer,
};

use super::AccessService;

impl AccessService {
    /// Applies the caller's workspace cap to the permission their handler
    /// already checked globally. System actors and reads without a specific
    /// required permission are left to the existing visibility rules.
    pub async fn require(&self, viewer: Viewer, workspace_id: Uuid) -> AppResult<()> {
        if viewer.is_system() {
            return Ok(());
        }
        let Some(required) = viewer.required else {
            return Ok(());
        };
        let cap = repository::member_role(&self.db, workspace_id, viewer.user_id).await?;
        if permission::is_allowed(viewer.role, cap, required) {
            Ok(())
        } else {
            Err(AppError::Forbidden)
        }
    }

    /// A disabled feature is a hidden capability: `404`, not `403`.
    pub async fn require_feature(&self, workspace_id: Uuid, feature: Feature) -> AppResult<()> {
        if repository::feature_enabled(&self.db, workspace_id, feature).await? {
            Ok(())
        } else {
            Err(AppError::NotFound)
        }
    }

    /// Workspace settings may be changed by global Admin or by a workspace
    /// manager-capable member (Manage cap, global role != Developer).
    pub async fn require_manager(
        &self,
        session: &AuthSession,
        workspace_id: Uuid,
    ) -> AppResult<()> {
        let visible = crate::workspaces::repository::find_visible(
            &self.db,
            workspace_id,
            session.user.id,
            session.user.role == Role::Admin,
        )
        .await?
        .is_some();
        if !visible {
            return Err(AppError::NotFound);
        }
        if session.user.role == Role::Admin {
            return Ok(());
        }
        let cap = repository::member_role(&self.db, workspace_id, session.user.id).await?;
        if cap == Some(super::super::model::WorkspaceRole::Manage)
            && session.user.role != Role::Developer
        {
            Ok(())
        } else {
            Err(AppError::Forbidden)
        }
    }
}
