//! Stopped time entries grouped by epic. A running timer is never included.

use sqlx::PgExecutor;
use uuid::Uuid;

use crate::reporting::model::{Scope, TaskFilters};

#[derive(Debug, Clone)]
pub struct EpicTimeRow {
    pub epic_id: Option<Uuid>,
    pub name: String,
    pub seconds: i64,
}

pub async fn time_by_epic(
    executor: impl PgExecutor<'_>,
    scope: Scope,
    filters: TaskFilters,
) -> Result<Vec<EpicTimeRow>, sqlx::Error> {
    sqlx::query_file_as!(
        EpicTimeRow,
        "queries/dashboards/metrics/time/time_by_epic.sql",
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
