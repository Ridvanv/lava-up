//! Dispatch from a saved configuration to its per-request payload.

mod fields;
mod merge;
mod status;
mod tasks;
mod time;
mod workload;

use super::DashboardService;
use crate::{
    dashboards::{
        config::WidgetConfig,
        dto::{NoteData, WidgetData},
        model::{Dashboard, Widget},
    },
    error::AppResult,
    workspaces::model::Viewer,
};

pub(super) async fn widget(
    service: &DashboardService,
    viewer: Viewer,
    dashboard: &Dashboard,
    widget: &Widget,
) -> AppResult<WidgetData> {
    match &*widget.configuration {
        WidgetConfig::StatusBreakdown {
            scope,
            filters,
            group_by,
        } => status::compute(service, viewer, dashboard, *scope, *filters, *group_by).await,
        WidgetConfig::Workload { scope, filters } => {
            workload::compute(service, viewer, dashboard, *scope, *filters).await
        }
        WidgetConfig::SprintBurndown { sprint_id } => Ok(WidgetData::SprintBurndown(
            super::burndown::compute(&service.db, viewer, dashboard, *sprint_id).await?,
        )),
        WidgetConfig::TimeTracked {
            scope,
            filters,
            group_by,
        } => time::compute(service, viewer, dashboard, *scope, *filters, *group_by).await,
        WidgetConfig::CustomFieldSummary {
            scope,
            filters,
            field_id,
        } => fields::compute(service, viewer, dashboard, *scope, *filters, *field_id).await,
        WidgetConfig::TaskList {
            group_id,
            filter,
            sort,
            limit,
        } => tasks::compute(service, viewer, dashboard, *group_id, filter, sort, *limit).await,
        WidgetConfig::Note { markdown } => Ok(WidgetData::Note(NoteData {
            markdown: markdown.clone(),
        })),
    }
}
