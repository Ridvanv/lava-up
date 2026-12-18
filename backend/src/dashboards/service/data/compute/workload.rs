//! Open tasks and their points per assignee, merged across visible scopes.

use crate::{
    dashboards::{
        config::{MetricFilters, ScopeConfig},
        dto::{WidgetData, WorkloadData},
        repository::metrics,
        service::DashboardService,
    },
    error::AppResult,
    workspaces::model::Viewer,
};

use super::merge::{merge_workload, task_filters};

pub(super) async fn compute(
    service: &DashboardService,
    viewer: Viewer,
    dashboard: &crate::dashboards::model::Dashboard,
    scope: ScopeConfig,
    filters: MetricFilters,
) -> AppResult<WidgetData> {
    let scopes = service.visible_scopes(viewer, dashboard, scope).await?;
    let mut rows = Vec::new();
    for part in scopes {
        for row in metrics::workload(&service.db, part, task_filters(filters)).await? {
            merge_workload(&mut rows, row);
        }
    }
    rows.sort_by(|left, right| {
        left.display_name
            .to_lowercase()
            .cmp(&right.display_name.to_lowercase())
            .then_with(|| left.user_id.cmp(&right.user_id))
    });
    Ok(WorkloadData { rows }.into())
}
