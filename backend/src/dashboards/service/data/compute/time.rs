//! Estimated versus stopped time, grouped by user or epic. Running timers are
//! excluded by the shared time-tracking and reporting queries.

use crate::{
    dashboards::{
        config::{MetricFilters, ScopeConfig, TimeGrouping},
        dto::{TimeTrackedData, WidgetData},
        repository::metrics,
        service::DashboardService,
    },
    error::AppResult,
    reporting::dto::UserTimeResponse,
    workspaces::model::Viewer,
};

use super::merge::{merge_epic_time, merge_user_time, task_filters};

pub(super) async fn compute(
    service: &DashboardService,
    viewer: Viewer,
    dashboard: &crate::dashboards::model::Dashboard,
    scope: ScopeConfig,
    filters: MetricFilters,
    group_by: TimeGrouping,
) -> AppResult<WidgetData> {
    let scopes = service.visible_scopes(viewer, dashboard, scope).await?;
    let mut estimate_minutes = 0;
    let mut spent_seconds = 0;
    let mut by_user = Vec::new();
    let mut by_epic = Vec::new();

    for part in scopes {
        let overview = service
            .reporting
            .overview(viewer, part, task_filters(filters))
            .await?;
        estimate_minutes += overview.time.estimate_minutes;
        spent_seconds += overview.time.spent_seconds;
        match group_by {
            TimeGrouping::User => {
                for row in overview.time.by_user {
                    merge_user_time(&mut by_user, UserTimeResponse::from(row));
                }
            }
            TimeGrouping::Epic => {
                for row in metrics::time_by_epic(&service.db, part, task_filters(filters)).await? {
                    merge_epic_time(&mut by_epic, row);
                }
            }
        }
    }

    Ok(match group_by {
        TimeGrouping::User => TimeTrackedData::User {
            estimate_minutes,
            spent_seconds,
            by_user,
        }
        .into(),
        TimeGrouping::Epic => TimeTrackedData::Epic {
            estimate_minutes,
            spent_seconds,
            by_epic,
        }
        .into(),
    })
}
