//! The series link of an occurrence task.

use sqlx::PgExecutor;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::tasks::recurrence::model::Mode;

/// A task that is an occurrence, with the state of its series.
#[derive(Debug, Clone)]
pub struct OccurrenceLink {
    pub series_id: Uuid,
    pub mode: Mode,
    pub occurrences: i32,
    pub schedule_version: i32,
    pub latest_task_id: Option<Uuid>,
    pub stopped_at: Option<OffsetDateTime>,
    pub occurrence_no: i32,
}

/// The series link of a task, or `None` if the task is not an occurrence.
pub async fn occurrence_link(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
) -> Result<Option<OccurrenceLink>, sqlx::Error> {
    sqlx::query_file_as!(
        OccurrenceLink,
        "queries/tasks/recurrence/link/occurrence_link.sql",
        task_id,
    )
    .fetch_optional(executor)
    .await
}
