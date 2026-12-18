//! One custom field's aggregates over the leaf tasks of every visible scope.
//! The reporting query already excludes parents that have subtasks.

use crate::{
    dashboards::{
        config::{MetricFilters, ScopeConfig},
        dto::{CustomFieldSummaryData, WidgetData},
        service::DashboardService,
    },
    error::AppResult,
    reporting::dto::{DropdownOptionCountResponse, NumberFieldSummaryResponse},
    workspaces::model::Viewer,
};
use uuid::Uuid;

use super::merge::task_filters;

pub(super) async fn compute(
    service: &DashboardService,
    viewer: Viewer,
    dashboard: &crate::dashboards::model::Dashboard,
    scope: ScopeConfig,
    filters: MetricFilters,
    field_id: Uuid,
) -> AppResult<WidgetData> {
    let include =
        crate::access::enforce::include_manager_fields(&service.db, viewer, dashboard.workspace_id)
            .await?;
    if !include {
        let visible: std::collections::HashSet<Uuid> =
            crate::access::repository::visible_field_ids(
                &service.db,
                dashboard.workspace_id,
                false,
            )
            .await?
            .into_iter()
            .collect();
        if !visible.contains(&field_id) {
            return Err(crate::error::AppError::field(
                "configuration.field_id",
                "must be an active number or dropdown field of this workspace",
            ));
        }
    }
    let scopes = service.visible_scopes(viewer, dashboard, scope).await?;
    let mut numbers: Vec<NumberFieldSummaryResponse> = Vec::new();
    let mut dropdowns: Vec<DropdownOptionCountResponse> = Vec::new();

    for part in scopes {
        let overview = service
            .reporting
            .overview(viewer, part, task_filters(filters))
            .await?;
        for row in overview.fields.numbers {
            if row.field_id == field_id {
                merge_number(&mut numbers, NumberFieldSummaryResponse::from(row));
            }
        }
        for row in overview.fields.dropdowns {
            if row.field_id == field_id {
                merge_dropdown(&mut dropdowns, DropdownOptionCountResponse::from(row));
            }
        }
    }

    Ok(CustomFieldSummaryData {
        field_id,
        numbers,
        dropdowns,
    }
    .into())
}

fn merge_number(rows: &mut Vec<NumberFieldSummaryResponse>, row: NumberFieldSummaryResponse) {
    if let Some(existing) = rows.iter_mut().find(|item| item.field_id == row.field_id) {
        existing.value_count += row.value_count;
        existing.sum += row.sum;
        existing.average = if existing.value_count == 0 {
            0.0
        } else {
            existing.sum / existing.value_count as f64
        };
    } else {
        rows.push(row);
    }
}

fn merge_dropdown(rows: &mut Vec<DropdownOptionCountResponse>, row: DropdownOptionCountResponse) {
    if let Some(existing) = rows.iter_mut().find(|item| item.option_id == row.option_id) {
        existing.count += row.count;
    } else {
        rows.push(row);
    }
}
