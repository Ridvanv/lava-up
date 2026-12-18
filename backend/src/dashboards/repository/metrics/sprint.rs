//! Sprint facts and the status-change history used to replay a burndown.

use sqlx::PgExecutor;
use time::{Date, OffsetDateTime};
use uuid::Uuid;

use crate::statuses::model::StatusCategory;

#[derive(Debug, Clone)]
pub struct SprintInfo {
    pub id: Uuid,
    pub name: String,
    pub start_date: Date,
    pub end_date: Date,
}

pub async fn sprint_info(
    executor: impl PgExecutor<'_>,
    sprint_id: Uuid,
) -> Result<Option<SprintInfo>, sqlx::Error> {
    sqlx::query_file_as!(
        SprintInfo,
        "queries/dashboards/metrics/sprint/sprint_info.sql",
        sprint_id,
    )
    .fetch_optional(executor)
    .await
}

/// One task and every status change recorded for it. The service replays these
/// changes day by day to build the burndown line.
#[derive(Debug, Clone)]
pub struct BurndownTaskRow {
    pub task_id: Uuid,
    pub points: i32,
    pub current_status: Uuid,
    pub occurred_at: Option<OffsetDateTime>,
    pub from_status: Option<String>,
    pub to_status: Option<String>,
}

pub async fn burndown_tasks(
    executor: impl PgExecutor<'_>,
    sprint_id: Uuid,
) -> Result<Vec<BurndownTaskRow>, sqlx::Error> {
    sqlx::query_file_as!(
        BurndownTaskRow,
        "queries/dashboards/metrics/sprint/burndown_tasks.sql",
        sprint_id,
    )
    .fetch_all(executor)
    .await
}

#[derive(Debug, Clone)]
pub struct StatusCategoryRow {
    pub id: Uuid,
    pub category: StatusCategory,
}

pub async fn status_categories(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
) -> Result<Vec<StatusCategoryRow>, sqlx::Error> {
    sqlx::query_file_as!(
        StatusCategoryRow,
        "queries/dashboards/metrics/sprint/status_categories.sql",
        group_id,
    )
    .fetch_all(executor)
    .await
}
