//! SQL for `task_field_values` and `task_field_labels`. No business rules here.

use sqlx::{PgConnection, PgExecutor};
use time::{Date, OffsetDateTime};
use uuid::Uuid;

use crate::tasks::fields::model::FieldKind;

/// Foreign key that only lets members of the task's group be a user value.
pub const USER_GROUP_MEMBER_FOREIGN_KEY: &str = "task_field_values_user_fkey";

/// A value row: exactly the column of `kind` is set (see the table's checks).
pub struct StoredValue<'a> {
    pub task_id: Uuid,
    pub group_id: Uuid,
    pub field_id: Uuid,
    pub kind: FieldKind,
    pub text_value: Option<&'a str>,
    pub number_value: Option<f64>,
    pub date_value: Option<Date>,
    pub bool_value: Option<bool>,
    pub option_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    pub sort_key: Option<i64>,
    pub match_key: &'a str,
    pub updated_by: Option<Uuid>,
}

/// Sets the task's value of the field, replacing an earlier one.
pub async fn upsert(
    executor: impl PgExecutor<'_>,
    value: &StoredValue<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/tasks/fields/values/upsert.sql",
        value.task_id,
        value.group_id,
        value.field_id,
        value.kind as FieldKind,
        value.text_value,
        value.number_value,
        value.date_value,
        value.bool_value,
        value.option_id,
        value.user_id,
        value.sort_key,
        value.match_key,
        value.updated_by,
    )
    .execute(executor)
    .await?;
    Ok(())
}

/// Replaces the task's labels of the field with `option_ids`.
pub async fn set_labels(
    connection: &mut PgConnection,
    task_id: Uuid,
    group_id: Uuid,
    field_id: Uuid,
    option_ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/tasks/fields/values/set_labels_delete_task_field_labels.sql",
        task_id,
        field_id,
    )
    .execute(&mut *connection)
    .await?;
    sqlx::query_file!(
        "queries/tasks/fields/values/set_labels_insert_task_field_labels.sql",
        task_id,
        group_id,
        field_id,
        option_ids,
    )
    .execute(&mut *connection)
    .await?;
    Ok(())
}

/// Removes the task's value of the field (any kind). Returns `false` if it
/// had none.
pub async fn clear(
    connection: &mut PgConnection,
    task_id: Uuid,
    field_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let values = sqlx::query_file!(
        "queries/tasks/fields/values/clear_delete_task_field_values.sql",
        task_id,
        field_id,
    )
    .execute(&mut *connection)
    .await?;
    let labels = sqlx::query_file!(
        "queries/tasks/fields/values/set_labels_delete_task_field_labels.sql",
        task_id,
        field_id,
    )
    .execute(&mut *connection)
    .await?;
    Ok(values.rows_affected() + labels.rows_affected() > 0)
}

/// Current value timestamp, the optimistic-concurrency token.
pub async fn updated_at(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
    field_id: Uuid,
) -> Result<Option<OffsetDateTime>, sqlx::Error> {
    let row = sqlx::query_file_scalar!(
        "queries/tasks/fields/values/updated_at.sql",
        task_id,
        field_id
    )
    .fetch_optional(executor)
    .await?;
    Ok(row.flatten())
}

/// Current JSON value for a task field, if present.
pub async fn current_json(
    executor: impl PgExecutor<'_> + Copy,
    task_id: Uuid,
    field_id: Uuid,
) -> Result<Option<serde_json::Value>, sqlx::Error> {
    let row = sqlx::query_file!(
        "queries/tasks/fields/values/current_json_select_task_field_values.sql",
        task_id,
        field_id
    )
    .fetch_optional(executor)
    .await?;
    if let Some(row) = row {
        let as_string = |id: Uuid| serde_json::Value::String(id.to_string());
        let value = match row.kind.as_str() {
            "text" | "url" | "email" => row.text_value.map(serde_json::Value::String),
            "number" => row
                .number_value
                .and_then(serde_json::Number::from_f64)
                .map(serde_json::Value::Number),
            "date" => row
                .date_value
                .map(|date: Date| serde_json::Value::String(date.to_string())),
            "checkbox" => row.bool_value.map(serde_json::Value::Bool),
            "dropdown" => row.option_id.map(as_string),
            "user" => row.user_id.map(as_string),
            _ => None,
        };
        return Ok(value);
    }
    let labels = sqlx::query_file_scalar!(
        "queries/tasks/fields/values/current_json_select_task_field_labels.sql",
        task_id,
        field_id
    )
    .fetch_all(executor)
    .await?;
    if labels.is_empty() {
        Ok(None)
    } else {
        Ok(Some(serde_json::Value::Array(
            labels
                .into_iter()
                .map(|id| serde_json::Value::String(id.to_string()))
                .collect(),
        )))
    }
}
