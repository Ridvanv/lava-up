//! A saved task list: the stored filter and sort run through the same task
//! service as the live list endpoint, so access and field rules are identical.

use uuid::Uuid;

use crate::{
    dashboards::{
        config::{SavedTaskFilter, SavedTaskSort, ScopeConfig},
        dto::{TaskListData, WidgetData},
        service::DashboardService,
    },
    error::{AppError, AppResult},
    pagination::SortedPageRequest,
    tasks::{filter::RequestedFieldFilter, values::TaskSearch},
    workspaces::model::Viewer,
};

use super::merge::task_order;

pub(super) async fn compute(
    service: &DashboardService,
    viewer: Viewer,
    dashboard: &crate::dashboards::model::Dashboard,
    group_id: Uuid,
    filter: &SavedTaskFilter,
    sort: &SavedTaskSort,
    limit: i64,
) -> AppResult<WidgetData> {
    let scopes = service
        .visible_scopes(viewer, dashboard, ScopeConfig::Group { id: group_id })
        .await?;
    let group_id = scopes[0].id();

    let mut task_filter = filter.clone().into_filter();
    task_filter.search = match filter.search.as_deref() {
        Some(raw) => TaskSearch::parse(raw)
            .map_err(|message| AppError::field("configuration.filter.search", message))?,
        None => None,
    };
    let field_filter = if let Some(field_id) = filter.field_id {
        let include = crate::access::enforce::include_manager_fields(
            &service.db,
            viewer,
            dashboard.workspace_id,
        )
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
                return Err(AppError::field(
                    "configuration.filter.field_id",
                    "must be an active field of this workspace",
                ));
            }
        }
        Some(RequestedFieldFilter {
            field_id,
            value: filter.field_value.clone(),
        })
    } else {
        None
    };
    if let SavedTaskSort::Field { field_id } = sort {
        let include = crate::access::enforce::include_manager_fields(
            &service.db,
            viewer,
            dashboard.workspace_id,
        )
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
            if !visible.contains(field_id) {
                return Err(AppError::field(
                    "configuration.sort.field_id",
                    "must be an active field of this workspace",
                ));
            }
        }
    }

    let order = task_order(*sort);
    let page = SortedPageRequest {
        limit,
        sort_tag: order.tag(),
        after: None,
    };
    let tasks = service
        .tasks
        .list(viewer, group_id, &task_filter, field_filter, order, page)
        .await?;
    Ok(TaskListData {
        tasks: tasks.into_iter().map(Into::into).collect(),
    }
    .into())
}
