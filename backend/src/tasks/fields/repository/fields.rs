//! SQL for `custom_fields`. No business rules here.

use sqlx::PgExecutor;
use uuid::Uuid;

use crate::tasks::fields::model::{FieldKind, FieldRow};

/// Name of the unique index on field names per group.
pub const NAME_UNIQUE_INDEX: &str = "custom_fields_name_key";

/// A group's fields in order: the active ones, or the archived ones when
/// `archived`.
pub async fn list(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
    archived: bool,
) -> Result<Vec<FieldRow>, sqlx::Error> {
    sqlx::query_file_as!(
        FieldRow,
        "queries/tasks/fields/fields/list.sql",
        group_id,
        archived,
    )
    .fetch_all(executor)
    .await
}

pub async fn find(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<FieldRow>, sqlx::Error> {
    sqlx::query_file_as!(FieldRow, "queries/tasks/fields/fields/find.sql", id,)
        .fetch_optional(executor)
        .await
}

/// Every field of the group, archived ones included.
pub async fn count(executor: impl PgExecutor<'_>, group_id: Uuid) -> Result<i64, sqlx::Error> {
    sqlx::query_file_scalar!("queries/tasks/fields/fields/count.sql", group_id,)
        .fetch_one(executor)
        .await
}

/// Adds a field after the group's last one. The caller holds the group lock.
pub async fn insert(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
    name: &str,
    kind: FieldKind,
    created_by: Uuid,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/tasks/fields/fields/insert.sql",
        group_id,
        name,
        kind as FieldKind,
        created_by,
    )
    .fetch_one(executor)
    .await
}

pub async fn rename(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    name: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/tasks/fields/fields/rename.sql", id, name)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn set_archived(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    archived: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/tasks/fields/fields/set_archived.sql", id, archived,)
        .execute(executor)
        .await?;
    Ok(())
}

/// Deletes the field with its options and every task's value.
pub async fn delete(executor: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/tasks/fields/fields/delete.sql", id)
        .execute(executor)
        .await?;
    Ok(())
}

/// Gives the group's fields positions 1, 2, ... in the order of `ids`
/// (which lists every field of the group).
pub async fn reorder(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
    ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/tasks/fields/fields/reorder.sql", group_id, ids,)
        .execute(executor)
        .await?;
    Ok(())
}
