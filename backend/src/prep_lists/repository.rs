//! SQL for prep lists. No business rules here.

use sqlx::PgExecutor;
use time::OffsetDateTime;
use uuid::Uuid;

/// One prep list name per company, ignoring case.
pub const NAME_UNIQUE_INDEX: &str = "prep_lists_name_key";

pub struct PrepListRow {
    pub id: Uuid,
    pub name: String,
    pub steps: Vec<String>,
    pub updated_at: OffsetDateTime,
    pub project_ids: Vec<Uuid>,
}

/// Every prep list (or only `ids`), by name.
pub async fn list(
    executor: impl PgExecutor<'_>,
    ids: Option<&[Uuid]>,
) -> Result<Vec<PrepListRow>, sqlx::Error> {
    sqlx::query_file_as!(PrepListRow, "queries/prep_lists/list.sql", ids)
        .fetch_all(executor)
        .await
}

pub async fn insert(
    executor: impl PgExecutor<'_>,
    name: &str,
    steps: &[String],
    created_by: Uuid,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_file_scalar!("queries/prep_lists/insert.sql", name, steps, created_by)
        .fetch_one(executor)
        .await
}

/// `false` if there is no such list.
pub async fn update(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    name: Option<&str>,
    steps: Option<&[String]>,
) -> Result<bool, sqlx::Error> {
    let done = sqlx::query_file!("queries/prep_lists/update.sql", id, name, steps)
        .execute(executor)
        .await?;
    Ok(done.rows_affected() == 1)
}

/// `false` if there is no such list.
pub async fn delete(executor: impl PgExecutor<'_>, id: Uuid) -> Result<bool, sqlx::Error> {
    let done = sqlx::query_file!("queries/prep_lists/delete.sql", id)
        .execute(executor)
        .await?;
    Ok(done.rows_affected() == 1)
}

/// How many of `ids` are not active projects.
pub async fn missing_projects(
    executor: impl PgExecutor<'_>,
    ids: &[Uuid],
) -> Result<i64, sqlx::Error> {
    sqlx::query_file_scalar!("queries/prep_lists/missing_projects.sql", ids)
        .fetch_one(executor)
        .await
}

pub async fn unlink_projects(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    keep: &[Uuid],
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/prep_lists/unlink_projects.sql", id, keep)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn link_projects(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    project_ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/prep_lists/link_projects.sql", id, project_ids)
        .execute(executor)
        .await?;
    Ok(())
}
