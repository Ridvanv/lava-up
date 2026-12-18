//! Due-date board columns: one query builds every requested bucket, including
//! empty ones, and ranks the first cards of each. A second query loads those
//! cards with the same `Task` shape the status board uses.

use sqlx::{PgExecutor, types::Json};
use time::Date;
use uuid::Uuid;

use crate::{
    pagination::SortedPageRequest,
    reporting::model::{BoardFilters, DateBucketKind, DateRange},
};

/// One generated column and the ids of its first cards, in board order.
pub struct BucketRow {
    pub start: Date,
    pub task_count: i64,
    pub points: i64,
    pub task_ids: Json<Vec<Uuid>>,
}

/// Builds all buckets from `from` to `to`. The page request supplies both the
/// page size (one extra row tells us a column has more) and the keyset of the
/// last card; totals stay over every task, not just the current page.
pub async fn buckets(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
    range: DateRange,
    bucket: DateBucketKind,
    filters: BoardFilters,
    page: SortedPageRequest,
) -> Result<Vec<BucketRow>, sqlx::Error> {
    let after = page.after;
    sqlx::query_file_as!(
        BucketRow,
        "queries/reporting/board/buckets.sql",
        group_id,
        bucket.sql_unit(),
        range.from,
        range.to,
        filters.include_subtasks,
        filters.sprint_id,
        filters.epic_id,
        filters.assignee_id,
        filters.tag_id,
        filters.kind as Option<crate::tasks::model::TaskKind>,
        after.map(|cursor| cursor.value),
        after.map(|cursor| cursor.id),
        page.fetch_limit(),
    )
    .fetch_all(executor)
    .await
}
