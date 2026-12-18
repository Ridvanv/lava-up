//! Saving and arranging typed widgets. Every write first proves that the
//! caller may edit the owning dashboard and that its configuration is valid.

use uuid::Uuid;

use super::DashboardService;
use crate::{
    dashboards::{
        config::parse_config,
        dto::{NewWidget, PatchWidget, WidgetResponse},
        model::LayoutItem,
        repository::widgets,
    },
    error::{AppError, AppResult},
    validation::is_complete_order,
    workspaces::model::Viewer,
};

impl DashboardService {
    pub async fn create_widget(
        &self,
        viewer: Viewer,
        dashboard_id: Uuid,
        input: NewWidget,
    ) -> AppResult<WidgetResponse> {
        let dashboard = self.readable_dashboard(viewer, dashboard_id).await?;
        self.ensure_editor(viewer, &dashboard)?;
        self.validate_widget_config(dashboard.workspace_id, &input.configuration)
            .await?;
        Ok(widgets::insert(&self.db, dashboard_id, input).await?.into())
    }

    pub async fn update_widget(
        &self,
        viewer: Viewer,
        id: Uuid,
        patch: PatchWidget,
    ) -> AppResult<WidgetResponse> {
        let stored = widgets::find(&self.db, id)
            .await?
            .ok_or(AppError::NotFound)?;
        let dashboard = self.readable_dashboard(viewer, stored.dashboard_id).await?;
        self.ensure_editor(viewer, &dashboard)?;

        let kind = patch.kind.unwrap_or(stored.kind);
        let configuration = match patch.configuration {
            Some(raw) => parse_config(kind, &raw)?,
            None if kind != stored.kind => {
                return Err(AppError::field(
                    "configuration",
                    "is required when the widget kind changes",
                ));
            }
            None => stored.configuration.0,
        };
        self.validate_widget_config(dashboard.workspace_id, &configuration)
            .await?;
        let title = patch.title.unwrap_or(stored.title);
        let layout = patch.layout.unwrap_or(stored.layout.0);
        Ok(
            widgets::update(&self.db, id, kind, &title, layout, configuration)
                .await?
                .into(),
        )
    }

    pub async fn delete_widget(&self, viewer: Viewer, id: Uuid) -> AppResult<()> {
        let stored = widgets::find(&self.db, id)
            .await?
            .ok_or(AppError::NotFound)?;
        let dashboard = self.readable_dashboard(viewer, stored.dashboard_id).await?;
        self.ensure_editor(viewer, &dashboard)?;
        widgets::delete(&self.db, id).await?;
        Ok(())
    }

    /// Replaces every position in one transaction. A partial list, a repeated
    /// id, or an id from another dashboard is refused before any write.
    pub async fn set_layout(
        &self,
        viewer: Viewer,
        dashboard_id: Uuid,
        items: Vec<LayoutItem>,
    ) -> AppResult<Vec<WidgetResponse>> {
        let dashboard = self.readable_dashboard(viewer, dashboard_id).await?;
        self.ensure_editor(viewer, &dashboard)?;
        let stored = widgets::of_dashboard(&self.db, dashboard_id).await?;
        let current: Vec<Uuid> = stored.iter().map(|row| row.id).collect();
        let requested: Vec<Uuid> = items.iter().map(|item| item.id).collect();
        if !is_complete_order(&current, &requested) {
            return Err(AppError::field(
                "widgets",
                "must name every widget of this dashboard exactly once",
            ));
        }
        let mut connection = self.db.acquire().await?;
        for item in &items {
            let changed = widgets::place(&mut connection, dashboard_id, item).await?;
            if changed != 1 {
                return Err(AppError::NotFound);
            }
        }
        drop(connection);
        Ok(widgets::of_dashboard(&self.db, dashboard_id)
            .await?
            .into_iter()
            .map(Into::into)
            .collect())
    }
}
