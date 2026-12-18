//! Dashboard and scope visibility. Hidden resources are `404`, never `403`,
//! so a shared dashboard cannot be used to discover private groups.

use uuid::Uuid;

use super::DashboardService;
use crate::{
    dashboards::{config::ScopeConfig, model::Dashboard, repository::refs},
    error::{AppError, AppResult},
    groups,
    reporting::{model::Scope, repository::scope},
    workspaces::{self, model::Viewer},
};

impl DashboardService {
    /// A caller must be able to see the workspace before creating or listing
    /// dashboards in it.
    pub(super) async fn ensure_workspace_visible(
        &self,
        viewer: Viewer,
        workspace_id: Uuid,
    ) -> AppResult<()> {
        workspaces::repository::find_visible(
            &self.db,
            workspace_id,
            viewer.user_id,
            viewer.sees_all,
        )
        .await?
        .ok_or(AppError::NotFound)?;
        self.access
            .require_feature(workspace_id, crate::access::model::Feature::Dashboards)
            .await?;
        Ok(())
    }

    /// A dashboard readable by this viewer, or `404`.
    pub(super) async fn readable_dashboard(
        &self,
        viewer: Viewer,
        id: Uuid,
    ) -> AppResult<Dashboard> {
        let dashboard = super::super::repository::dashboards::find_visible(
            &self.db,
            id,
            viewer.user_id,
            viewer.sees_all,
        )
        .await?
        .ok_or(AppError::NotFound)?;
        // A workspace share is not visible to someone outside the workspace:
        // check both rules, not just the dashboard's own visibility.
        workspaces::repository::find_visible(
            &self.db,
            dashboard.workspace_id,
            viewer.user_id,
            viewer.sees_all,
        )
        .await?
        .ok_or(AppError::NotFound)?;
        self.access
            .require_feature(
                dashboard.workspace_id,
                crate::access::model::Feature::Dashboards,
            )
            .await?;
        Ok(dashboard)
    }

    /// Only the owner and admins may change a dashboard.
    pub(super) fn ensure_editor(&self, viewer: Viewer, dashboard: &Dashboard) -> AppResult<()> {
        if viewer.sees_all || dashboard.is_owner(viewer.user_id) {
            Ok(())
        } else {
            Err(AppError::Forbidden)
        }
    }

    /// A non-admin may share only with a group of the workspace they belong
    /// to. Admins may share with any group of the workspace.
    pub(super) async fn ensure_share_group(
        &self,
        viewer: Viewer,
        workspace_id: Uuid,
        group_id: Option<Uuid>,
    ) -> AppResult<()> {
        let Some(group_id) = group_id else {
            return Ok(());
        };
        if !refs::group_in_workspace(&self.db, group_id, workspace_id).await? {
            return Err(AppError::field(
                "group_id",
                "must belong to the dashboard workspace",
            ));
        }
        if viewer.sees_all || refs::group_has_member(&self.db, group_id, viewer.user_id).await? {
            Ok(())
        } else {
            Err(AppError::field("group_id", "must be a group you belong to"))
        }
    }

    /// Turns a configured scope into scopes that contain only groups this
    /// viewer may see. workspace scopes become one group scope per visible
    /// group; that is the extra dashboard rule on top of reporting.
    pub(super) async fn visible_scopes(
        &self,
        viewer: Viewer,
        dashboard: &Dashboard,
        configured: ScopeConfig,
    ) -> AppResult<Vec<Scope>> {
        match configured {
            ScopeConfig::Group { id } => {
                if !refs::group_in_workspace(&self.db, id, dashboard.workspace_id).await? {
                    return Err(AppError::field(
                        "configuration.scope.id",
                        "must belong to the dashboard workspace",
                    ));
                }
                self.ensure_group_visible(viewer, id).await?;
                Ok(vec![Scope::Group(id)])
            }
            ScopeConfig::Workspace { id } => {
                if id != dashboard.workspace_id {
                    return Err(AppError::field(
                        "configuration.scope.id",
                        "must be the dashboard workspace",
                    ));
                }
                self.ensure_workspace_visible(viewer, id).await?;
                let groups =
                    refs::visible_groups(&self.db, id, viewer.user_id, viewer.sees_all).await?;
                Ok(groups.into_iter().map(Scope::Group).collect())
            }
            ScopeConfig::Sprint { id } => {
                if !refs::sprint_in_workspace(&self.db, id, dashboard.workspace_id).await? {
                    return Err(AppError::field(
                        "configuration.scope.id",
                        "must belong to the dashboard workspace",
                    ));
                }
                let group_id = scope::sprint_group(&self.db, id)
                    .await?
                    .ok_or(AppError::NotFound)?;
                self.ensure_group_visible(viewer, group_id).await?;
                Ok(vec![Scope::Sprint(id)])
            }
            ScopeConfig::Epic { id } => {
                if !refs::epic_in_workspace(&self.db, id, dashboard.workspace_id).await? {
                    return Err(AppError::field(
                        "configuration.scope.id",
                        "must belong to the dashboard workspace",
                    ));
                }
                let group_id = scope::epic_group(&self.db, id)
                    .await?
                    .ok_or(AppError::NotFound)?;
                self.ensure_group_visible(viewer, group_id).await?;
                Ok(vec![Scope::Epic(id)])
            }
        }
    }

    async fn ensure_group_visible(&self, viewer: Viewer, id: Uuid) -> AppResult<()> {
        groups::repository::find_visible(&self.db, id, viewer.user_id, viewer.sees_all)
            .await?
            .ok_or(AppError::NotFound)?;
        Ok(())
    }
}
