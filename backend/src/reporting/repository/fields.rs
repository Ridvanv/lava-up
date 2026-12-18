//! Custom-field aggregates. Only leaf tasks count: a parent's own value is
//! excluded when it has subtasks, so one piece of work is never counted twice.

use sqlx::{PgExecutor, types::Json};

use crate::reporting::model::{FieldSummaries, Scope, TaskFilters};

/// Number-field sums/averages and dropdown-option counts in one query.
pub async fn summaries(
    executor: impl PgExecutor<'_>,
    scope: Scope,
    filters: TaskFilters,
    include_manager_fields: bool,
) -> Result<FieldSummaries, sqlx::Error> {
    let row: Json<FieldSummaries> = sqlx::query_file_scalar!(
        "queries/reporting/fields/summaries.sql",
        scope.kind(),
        scope.id(),
        filters.sprint_id,
        filters.epic_id,
        filters.assignee_id,
        filters.tag_id,
        filters.kind as Option<crate::tasks::model::TaskKind>,
        include_manager_fields,
    )
    .fetch_one(executor)
    .await?;
    Ok(row.0)
}
