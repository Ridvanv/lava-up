//! Per-request widget data. Nothing here is cached: a shared dashboard is
//! recomputed from the requesting viewer's visible groups every time.

mod burndown;
mod compute;

use uuid::Uuid;

use super::DashboardService;
use crate::{
    dashboards::{
        dto::{DashboardDataResponse, WidgetDataResponse},
        model::{Dashboard, Widget},
    },
    error::{AppError, AppResult},
    workspaces::model::Viewer,
};

impl DashboardService {
    pub async fn dashboard_data(
        &self,
        viewer: Viewer,
        dashboard_id: Uuid,
    ) -> AppResult<DashboardDataResponse> {
        let dashboard = self.readable_dashboard(viewer, dashboard_id).await?;
        let stored =
            crate::dashboards::repository::widgets::of_dashboard(&self.db, dashboard_id).await?;
        let mut widgets = Vec::with_capacity(stored.len());
        for widget in stored {
            widgets.push(self.compute(viewer, &dashboard, &widget).await?);
        }
        Ok(DashboardDataResponse {
            dashboard_id,
            widgets,
        })
    }

    pub async fn widget_data(
        &self,
        viewer: Viewer,
        widget_id: Uuid,
    ) -> AppResult<WidgetDataResponse> {
        let widget = crate::dashboards::repository::widgets::find(&self.db, widget_id)
            .await?
            .ok_or(AppError::NotFound)?;
        let dashboard = self.readable_dashboard(viewer, widget.dashboard_id).await?;
        self.compute(viewer, &dashboard, &widget).await
    }

    async fn compute(
        &self,
        viewer: Viewer,
        dashboard: &Dashboard,
        widget: &Widget,
    ) -> AppResult<WidgetDataResponse> {
        Ok(WidgetDataResponse {
            widget_id: widget.id,
            kind: widget.kind,
            title: widget.title.clone(),
            data: compute::widget(self, viewer, dashboard, widget).await?,
        })
    }
}
