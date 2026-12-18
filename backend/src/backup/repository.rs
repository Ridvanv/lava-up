use super::model::BackupRun;
use sqlx::PgExecutor;
use uuid::Uuid;

pub async fn insert_run(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    kind: &str,
) -> Result<BackupRun, sqlx::Error> {
    sqlx::query_file_as!(BackupRun, "queries/backup/insert_run.sql", id, kind)
        .fetch_one(executor)
        .await
}

pub async fn finish_run(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    ok: bool,
    object_name: Option<&str>,
    bytes: Option<i64>,
    error: Option<&str>,
    details: serde_json::Value,
) -> Result<(), sqlx::Error> {
    let status = if ok { "succeeded" } else { "failed" };
    sqlx::query_file!(
        "queries/backup/finish_run.sql",
        id,
        status,
        object_name,
        bytes,
        error,
        details
    )
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn list_runs(
    executor: impl PgExecutor<'_>,
    limit: i64,
) -> Result<Vec<BackupRun>, sqlx::Error> {
    sqlx::query_file_as!(BackupRun, "queries/backup/list_runs.sql", limit)
        .fetch_all(executor)
        .await
}

/// Fails runs of `kind` that have been "running" for longer than any backup
/// takes, so a crash does not block backups forever.
pub async fn fail_stale_runs(
    executor: impl PgExecutor<'_>,
    kind: &str,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query_file!("queries/backup/fail_stale_runs.sql", kind)
        .execute(executor)
        .await?;
    Ok(result.rows_affected())
}
