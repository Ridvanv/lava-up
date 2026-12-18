//! Tasks by status category or by individual status. Category counts come
//! straight from the reporting `scope_progress` rule; status rows use the same
//! `scope_tasks` set so the two groupings always agree.

use crate::{
    dashboards::{
        config::{ScopeConfig, StatusGrouping},
        dto::{StatusBreakdownData, WidgetData},
        repository::metrics,
        service::DashboardService,
    },
    error::AppResult,
    progress::Progress,
    workspaces::model::Viewer,
};

use super::merge::{merge_progress, merge_status, task_filters};

pub(super) async fn compute(
    service: &DashboardService,
    viewer: Viewer,
    dashboard: &crate::dashboards::model::Dashboard,
    scope: ScopeConfig,
    filters: crate::dashboards::config::MetricFilters,
    group_by: StatusGrouping,
) -> AppResult<WidgetData> {
    let scopes = service.visible_scopes(viewer, dashboard, scope).await?;
    match group_by {
        StatusGrouping::Category => {
            let mut total = Progress::default();
            for part in scopes {
                let overview = service
                    .reporting
                    .overview(viewer, part, task_filters(filters))
                    .await?;
                merge_progress(&mut total, overview.progress);
            }
            Ok(StatusBreakdownData::Category {
                progress: total.into(),
            }
            .into())
        }
        StatusGrouping::Status => {
            let mut rows = Vec::new();
            for part in scopes {
                for row in metrics::status_counts(&service.db, part, task_filters(filters)).await? {
                    merge_status(&mut rows, row);
                }
            }
            Ok(StatusBreakdownData::Status { rows }.into())
        }
    }
}
