//! Work note queries.

use serde::Serialize;
use sqlx::PgExecutor;
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

/// A note on the work done, written when the task moved into `status_name`.
#[derive(Serialize, ToSchema)]
pub struct WorkNoteResponse {
    pub id: Uuid,
    pub task_id: Uuid,
    pub status_id: Option<Uuid>,
    pub status_name: String,
    pub status_color: Option<String>,
    pub author_id: Option<Uuid>,
    pub author_name: Option<String>,
    pub body: String,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

pub async fn insert(
    ex: impl PgExecutor<'_>,
    task_id: Uuid,
    status_id: Uuid,
    status_name: &str,
    author_id: Option<Uuid>,
    body: &str,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/tasks/work_notes/insert.sql",
        task_id,
        status_id,
        status_name,
        author_id,
        body
    )
    .fetch_one(ex)
    .await
}

pub async fn list(
    ex: impl PgExecutor<'_>,
    task_id: Uuid,
) -> Result<Vec<WorkNoteResponse>, sqlx::Error> {
    sqlx::query_file_as!(
        WorkNoteResponse,
        "queries/tasks/work_notes/list.sql",
        task_id
    )
    .fetch_all(ex)
    .await
}
