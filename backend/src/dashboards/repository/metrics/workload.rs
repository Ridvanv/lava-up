//! Open work per assignee, including the unassigned row.

use sqlx::PgExecutor;
use uuid::Uuid;

use crate::reporting::model::{Scope, TaskFilters};

#[derive(Debug, Clone)]
pub struct WorkloadRow {
    pub user_id: Option<Uuid>,
    pub display_name: String,
    pub open_tasks: i64,
    pub open_points: i64,
}

pub async fn workload(
    executor: impl PgExecutor<'_>,
    scope: Scope,
    filters: TaskFilters,
) -> Result<Vec<WorkloadRow>, sqlx::Error> {
    sqlx::query_file_as!(
        WorkloadRow,
        "queries/dashboards/metrics/workload/workload.sql",
        scope.kind(),
        scope.id(),
        filters.sprint_id,
        filters.epic_id,
        filters.assignee_id,
        filters.tag_id,
        filters.kind as Option<crate::tasks::model::TaskKind>,
    )
    .fetch_all(executor)
    .await
}
