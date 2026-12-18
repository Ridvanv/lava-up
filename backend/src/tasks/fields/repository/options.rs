//! SQL for `custom_field_options`. No business rules here.

use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

use crate::tasks::fields::model::{FieldKind, FieldOption};

/// Name of the unique index on option names per field.
pub const NAME_UNIQUE_INDEX: &str = "custom_field_options_name_key";

/// The options of the given fields, ordered by field and position.
pub async fn of_fields(
    executor: impl PgExecutor<'_>,
    field_ids: &[Uuid],
) -> Result<Vec<FieldOption>, sqlx::Error> {
    sqlx::query_file_as!(
        FieldOption,
        "queries/tasks/fields/options/of_fields.sql",
        field_ids,
    )
    .fetch_all(executor)
    .await
}

pub async fn find(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<FieldOption>, sqlx::Error> {
    sqlx::query_file_as!(FieldOption, "queries/tasks/fields/options/find.sql", id,)
        .fetch_optional(executor)
        .await
}

pub async fn count(executor: impl PgExecutor<'_>, field_id: Uuid) -> Result<i64, sqlx::Error> {
    sqlx::query_file_scalar!("queries/tasks/fields/options/count.sql", field_id,)
        .fetch_one(executor)
        .await
}

/// Adds an option after the field's last one. The caller holds the group lock.
pub async fn insert(
    executor: impl PgExecutor<'_>,
    field_id: Uuid,
    field_kind: FieldKind,
    name: &str,
    color: &str,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/tasks/fields/options/insert.sql",
        field_id,
        field_kind as FieldKind,
        name,
        color,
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
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/tasks/fields/options/update.sql", id, name, color,)
        .execute(executor)
        .await?;
    Ok(())
}

/// Deletes the option; values that chose it are removed.
pub async fn delete(executor: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/tasks/fields/options/delete.sql", id)
        .execute(executor)
        .await?;
    Ok(())
}

/// Gives the field's options positions 1, 2, ... in the order of `ids`, and
/// moves dropdown values' sort keys along (a dropdown sorts by its option's
/// position, see `FieldValue::sort_key`).
pub async fn reorder(
    connection: &mut PgConnection,
    field_id: Uuid,
    ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/tasks/fields/options/reorder_update_custom_field_options.sql",
        field_id,
        ids,
    )
    .execute(&mut *connection)
    .await?;
    sqlx::query_file!(
        "queries/tasks/fields/options/reorder_update_task_field_values.sql",
        field_id,
    )
    .execute(&mut *connection)
    .await?;
    Ok(())
}
