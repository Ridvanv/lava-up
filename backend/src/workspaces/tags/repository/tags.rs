//! SQL for the `tags` table (a workspace's tag list). No business rules here.

use sqlx::PgExecutor;
use uuid::Uuid;

use crate::workspaces::tags::model::Tag;

/// Name of the unique index on tag names per workspace.
pub const NAME_UNIQUE_INDEX: &str = "tags_name_key";

/// The workspace's tags in alphabetical order.
pub async fn list(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
) -> Result<Vec<Tag>, sqlx::Error> {
    sqlx::query_file_as!(Tag, "queries/workspaces/tags/tags/list.sql", workspace_id,)
        .fetch_all(executor)
        .await
}

pub async fn find(executor: impl PgExecutor<'_>, id: Uuid) -> Result<Option<Tag>, sqlx::Error> {
    sqlx::query_file_as!(Tag, "queries/workspaces/tags/tags/find.sql", id,)
        .fetch_optional(executor)
        .await
}

pub async fn find_by_name(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
    name: &str,
) -> Result<Option<Tag>, sqlx::Error> {
    sqlx::query_file_as!(
        Tag,
        "queries/workspaces/tags/tags/find_by_name.sql",
        workspace_id,
        name,
    )
    .fetch_optional(executor)
    .await
}

pub async fn count(executor: impl PgExecutor<'_>, workspace_id: Uuid) -> Result<i64, sqlx::Error> {
    sqlx::query_file_scalar!("queries/workspaces/tags/tags/count.sql", workspace_id,)
        .fetch_one(executor)
        .await
}

pub async fn insert(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
    name: &str,
    color: &str,
    created_by: Option<Uuid>,
) -> Result<Tag, sqlx::Error> {
    sqlx::query_file_as!(
        Tag,
        "queries/workspaces/tags/tags/insert.sql",
        workspace_id,
        name,
        color,
        created_by,
    )
    .fetch_one(executor)
    .await
}

/// Sets the given fields; `None` leaves a field unchanged.
pub async fn update(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    name: Option<&str>,
    color: Option<&str>,
) -> Result<Tag, sqlx::Error> {
    sqlx::query_file_as!(
        Tag,
        "queries/workspaces/tags/tags/update.sql",
        id,
        name,
        color,
    )
    .fetch_one(executor)
    .await
}

/// Deletes the tag; the database removes it from everything that carries it.
pub async fn delete(executor: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/workspaces/tags/tags/delete.sql", id)
        .execute(executor)
        .await?;
    Ok(())
}
