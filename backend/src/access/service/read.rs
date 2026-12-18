//! Read side of the resolved access contract.

use crate::{
    auth::{AuthSession, Permission, permission::permissions_for},
    error::AppResult,
};

use super::AccessService;
use crate::access::{
    model::{AccessResponse, MemberRoleResponse, WorkspaceAccess},
    permission, repository,
};

impl AccessService {
    /// Everything the client needs to hide actions. Authorization still happens
    /// on every request in the backend.
    pub async fn access(&self, session: &AuthSession) -> AppResult<AccessResponse> {
        let global = session.user.role;
        let sees_all = session.has_permission(Permission::WorkspacesManage);
        let rows = repository::visible_workspaces(&self.db, session.user.id, sees_all).await?;
        let mut workspaces = Vec::with_capacity(rows.len());

        for (workspace_id, name, cap) in rows {
            let features = repository::feature_states(&self.db, workspace_id).await?;
            let sees_manager_fields = permission::can_see_field(Some(cap), global, true);
            let visible_field_ids =
                repository::visible_field_ids(&self.db, workspace_id, sees_manager_fields).await?;
            let features = features.into_iter().filter(|state| state.enabled).collect();
            workspaces.push(WorkspaceAccess {
                workspace_id,
                name,
                permissions: permission::effective(global, Some(cap)),
                workspace_role: cap,
                features,
                visible_field_ids,
            });
        }

        Ok(AccessResponse {
            permissions: permissions_for(global),
            workspaces,
        })
    }

    /// One member's effective permissions, for the role management response.
    pub async fn member_role(
        &self,
        workspace_id: uuid::Uuid,
        user_id: uuid::Uuid,
    ) -> AppResult<MemberRoleResponse> {
        let cap = repository::member_role(&self.db, workspace_id, user_id)
            .await?
            .ok_or(crate::error::AppError::NotFound)?;
        let user = crate::users::repository::find_by_id(&self.db, user_id)
            .await?
            .ok_or(crate::error::AppError::NotFound)?;
        Ok(MemberRoleResponse {
            user_id,
            global_role: user.role,
            workspace_role: cap,
            permissions: permission::effective(user.role, Some(cap)),
        })
    }
}
