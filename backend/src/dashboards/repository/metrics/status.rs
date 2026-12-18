//! Per-status task and point counts, using the shared status categories.

use sqlx::PgExecutor;
use uuid::Uuid;

use crate::{
    reporting::model::{Scope, TaskFilters},
    statuses::model::StatusCategory,
};

#[derive(Debug, Clone)]
pub struct StatusRow {
    pub id: Uuid,
    pub name: String,
    pub category: StatusCategory,
    pub task_count: i64,
    pub points: i64,
}

pub async fn status_counts(
    executor: impl PgExecutor<'_>,
    scope: Scope,
    filters: TaskFilters,
) -> Result<Vec<StatusRow>, sqlx::Error> {
    sqlx::query_file_as!(
        StatusRow,
        "queries/dashboards/metrics/status/status_counts.sql",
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
