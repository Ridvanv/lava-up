//! Aggregate SQL shared by all overview endpoints. Every statement uses the
//! same `scope_tasks` definition, so no row is fetched just to be counted in
//! Rust and no query can disagree about what is in scope.

use sqlx::{PgExecutor, types::Json};

use crate::{
    progress::Progress,
    reporting::model::{Scope, TaskFilters, TimeSummary, UserTime},
};

/// Task counts, unassigned count, own estimates and stopped time in one query.
pub struct SummaryRow {
    pub total_tasks: i64,
    pub unassigned_tasks: i64,
    pub estimate_minutes: i64,
    pub spent_seconds: i64,
}

pub async fn progress(
    executor: impl PgExecutor<'_>,
    scope: Scope,
    filters: TaskFilters,
) -> Result<Progress, sqlx::Error> {
    let row: Json<Progress> = sqlx::query_file_scalar!(
        "queries/reporting/overview/progress.sql",
        scope.kind(),
        scope.id(),
        filters.sprint_id,
        filters.epic_id,
        filters.assignee_id,
        filters.tag_id,
        filters.kind as Option<crate::tasks::model::TaskKind>,
    )
    .fetch_one(executor)
    .await?;
    Ok(row.0)
}

/// Task counts, unassigned count, own estimates and stopped time in one query.
pub async fn summary(
    executor: impl PgExecutor<'_>,
    scope: Scope,
    filters: TaskFilters,
) -> Result<SummaryRow, sqlx::Error> {
    sqlx::query_file_as!(
        SummaryRow,
        "queries/reporting/overview/summary.sql",
        scope.kind(),
        scope.id(),
        filters.sprint_id,
        filters.epic_id,
        filters.assignee_id,
        filters.tag_id,
        filters.kind as Option<crate::tasks::model::TaskKind>,
    )
    .fetch_one(executor)
    .await
}

/// Stopped seconds per user over the same scope and filters.
pub async fn spent_by_user(
    executor: impl PgExecutor<'_>,
    scope: Scope,
    filters: TaskFilters,
) -> Result<Vec<UserTime>, sqlx::Error> {
    sqlx::query_file_as!(
        UserTime,
        "queries/reporting/overview/spent_by_user.sql",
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

/// Builds the time part of an overview from one query's two results.
pub fn time_summary(summary: SummaryRow, by_user: Vec<UserTime>) -> TimeSummary {
    TimeSummary {
        estimate_minutes: summary.estimate_minutes,
        spent_seconds: summary.spent_seconds,
        by_user,
    }
}
