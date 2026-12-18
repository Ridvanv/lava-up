//! Runs: a document being written in the background, and how it ended.

use sqlx::PgExecutor;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::ai::dto::{AiRunResponse, AiRunStatus};

struct RunRow {
    id: Uuid,
    workspace_id: Uuid,
    group_id: Uuid,
    list_name: String,
    name: String,
    scope: String,
    provider: String,
    model: String,
    task_count: i32,
    status: String,
    error: Option<String>,
    doc_id: Option<Uuid>,
    announced: bool,
    created_at: OffsetDateTime,
    finished_at: Option<OffsetDateTime>,
}

impl From<RunRow> for AiRunResponse {
    fn from(row: RunRow) -> Self {
        Self {
            id: row.id,
            workspace_id: row.workspace_id,
            group_id: row.group_id,
            list_name: row.list_name,
            name: row.name,
            scope: row.scope,
            provider: row.provider,
            model: row.model,
            task_count: row.task_count,
            status: match row.status.as_str() {
                "running" => AiRunStatus::Running,
                "succeeded" => AiRunStatus::Succeeded,
                _ => AiRunStatus::Failed,
            },
            error: row.error,
            doc_id: row.doc_id,
            announced: row.announced,
            created_at: row.created_at,
            finished_at: row.finished_at,
        }
    }
}

/// The caller's latest runs, or one of them when `id` is given.
pub async fn list(
    db: impl PgExecutor<'_>,
    user_id: Uuid,
    id: Option<Uuid>,
    limit: i64,
) -> Result<Vec<AiRunResponse>, sqlx::Error> {
    let rows = sqlx::query_file_as!(RunRow, "queries/ai/runs.sql", user_id, id, limit)
        .fetch_all(db)
        .await?;
    Ok(rows.into_iter().map(AiRunResponse::from).collect())
}

pub async fn finish(
    db: impl PgExecutor<'_>,
    id: Uuid,
    doc_id: Uuid,
    announced: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/ai/finish_run.sql", id, doc_id, announced)
        .execute(db)
        .await
        .map(|_| ())
}

pub async fn fail(db: impl PgExecutor<'_>, id: Uuid, error: &str) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/ai/fail_run.sql", id, error)
        .execute(db)
        .await
        .map(|_| ())
}
