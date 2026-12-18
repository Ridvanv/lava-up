//! Create, read, update, archive, restore and delete saved dashboards.

use uuid::Uuid;

use super::DashboardService;
use crate::{
    dashboards::{
        dto::{DashboardDetailResponse, NewDashboard, PatchDashboard},
        model::{Dashboard, DashboardVisibility},
        repository::{dashboards, widgets},
    },
    error::{AppError, AppResult},
    workspaces::model::Viewer,
};

impl DashboardService {
    pub async fn list(
        &self,
        viewer: Viewer,
        workspace_id: Uuid,
    ) -> AppResult<Vec<DashboardDetailResponse>> {
        self.ensure_workspace_visible(viewer, workspace_id).await?;
        let rows =
            dashboards::list_visible(&self.db, workspace_id, viewer.user_id, viewer.sees_all)
                .await?;
        self.details(rows).await
    }

    pub async fn create(
        &self,
        viewer: Viewer,
        workspace_id: Uuid,
        input: NewDashboard,
    ) -> AppResult<DashboardDetailResponse> {
        self.ensure_workspace_visible(viewer, workspace_id).await?;
        let group_id = resolve_visibility(input.visibility, input.group_id)?;
        self.ensure_share_group(viewer, workspace_id, group_id)
            .await?;
        let row = dashboards::insert(
            &self.db,
            workspace_id,
            viewer.user_id,
            &input.name,
            input.visibility,
            group_id,
        )
        .await?;
        self.detail(row).await
    }

    pub async fn get(&self, viewer: Viewer, id: Uuid) -> AppResult<DashboardDetailResponse> {
        let row = self.readable_dashboard(viewer, id).await?;
        self.detail(row).await
    }

    pub async fn update(
        &self,
        viewer: Viewer,
        id: Uuid,
        patch: PatchDashboard,
    ) -> AppResult<DashboardDetailResponse> {
        let current = self.readable_dashboard(viewer, id).await?;
        self.ensure_editor(viewer, &current)?;
        let visibility = patch.visibility.unwrap_or(current.visibility);
        let group_id = match patch.group_id {
            Some(group_id) => group_id,
            None if visibility == DashboardVisibility::Group => current.group_id,
            None => None,
        };
        let group_id = resolve_visibility(visibility, group_id)?;
        self.ensure_share_group(viewer, current.workspace_id, group_id)
            .await?;
        let name = patch.name.unwrap_or(current.name);
        let row = dashboards::update(&self.db, id, &name, visibility, group_id).await?;
        self.detail(row).await
    }

    pub async fn archive(&self, viewer: Viewer, id: Uuid) -> AppResult<()> {
        let row = self.readable_dashboard(viewer, id).await?;
        self.ensure_editor(viewer, &row)?;
        dashboards::archive(&self.db, id).await?;
        Ok(())
    }

    pub async fn restore(&self, viewer: Viewer, id: Uuid) -> AppResult<()> {
        let row = self.readable_dashboard(viewer, id).await?;
        self.ensure_editor(viewer, &row)?;
        dashboards::restore(&self.db, id).await?;
        Ok(())
    }

    pub async fn delete(&self, viewer: Viewer, id: Uuid) -> AppResult<()> {
        let row = self.readable_dashboard(viewer, id).await?;
        self.ensure_editor(viewer, &row)?;
        let mut connection = self.db.acquire().await?;
        dashboards::delete(&mut connection, id).await?;
        Ok(())
    }

    async fn details(&self, rows: Vec<Dashboard>) -> AppResult<Vec<DashboardDetailResponse>> {
        let mut result = Vec::with_capacity(rows.len());
        for row in rows {
            result.push(self.detail(row).await?);
        }
        Ok(result)
    }

    async fn detail(&self, row: Dashboard) -> AppResult<DashboardDetailResponse> {
        let saved = widgets::of_dashboard(&self.db, row.id).await?;
        Ok(DashboardDetailResponse {
            dashboard: row.into(),
            widgets: saved.into_iter().map(Into::into).collect(),
        })
    }
}

fn resolve_visibility(
    visibility: DashboardVisibility,
    group_id: Option<Uuid>,
) -> AppResult<Option<Uuid>> {
    match (visibility, group_id) {
        (DashboardVisibility::Group, Some(id)) => Ok(Some(id)),
        (DashboardVisibility::Group, None) => Err(AppError::field(
            "group_id",
            "is required for a group dashboard",
        )),
        (_, Some(_)) => Err(AppError::field(
            "group_id",
            "may only be set for a group dashboard",
        )),
        (_, None) => Ok(None),
    }
}
