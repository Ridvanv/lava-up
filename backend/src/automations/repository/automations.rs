//! SQL for the `automations` table. No business rules here.

use serde::Serialize;
use serde_json::Value;
use sqlx::{PgConnection, PgExecutor, types::Json};
use uuid::Uuid;

use crate::{
    automations::{
        config::{Action, Condition, Trigger},
        model::Automation,
    },
    error::AppError,
};

/// Name of the per-group unique name index.
pub const NAME_UNIQUE_INDEX: &str = "automations_name_key";

/// A new rule's stored fields.
pub struct NewAutomation<'a> {
    pub group_id: Uuid,
    pub name: &'a str,
    pub enabled: bool,
    pub trigger: &'a Trigger,
    pub conditions: &'a [Condition],
    pub actions: &'a [Action],
    pub created_by: Option<Uuid>,
    pub checkpoint: Option<Uuid>,
}

/// Inserts a rule and returns the stored row.
pub async fn insert(
    executor: impl PgExecutor<'_>,
    new: &NewAutomation<'_>,
) -> Result<Automation, sqlx::Error> {
    sqlx::query_file_as!(
        Automation,
        "queries/automations/automations/insert.sql",
        new.group_id,
        new.name,
        new.enabled,
        encode(new.trigger)?,
        encode(new.conditions)?,
        encode(new.actions)?,
        new.created_by,
        new.checkpoint,
    )
    .fetch_one(executor)
    .await
}

/// One rule, whoever asks. Access is checked by the service.
pub async fn find(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<Automation>, sqlx::Error> {
    sqlx::query_file_as!(Automation, "queries/automations/automations/find.sql", id,)
        .fetch_optional(executor)
        .await
}

/// A group's rules, in creation order.
pub async fn list_group(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
) -> Result<Vec<Automation>, sqlx::Error> {
    sqlx::query_file_as!(
        Automation,
        "queries/automations/automations/list_group.sql",
        group_id,
    )
    .fetch_all(executor)
    .await
}

/// Applies a full rule edit. `None` leaves `name` and `enabled` unchanged.
pub async fn update(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    name: Option<&str>,
    enabled: Option<bool>,
    trigger: &Trigger,
    conditions: &[Condition],
    actions: &[Action],
) -> Result<Option<Automation>, sqlx::Error> {
    sqlx::query_file_as!(
        Automation,
        "queries/automations/automations/update.sql",
        id,
        name,
        enabled,
        encode(trigger)?,
        encode(conditions)?,
        encode(actions)?,
    )
    .fetch_optional(executor)
    .await
}

/// Enables or disables a rule without rewriting its configuration.
pub async fn set_enabled(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    enabled: bool,
) -> Result<Option<Automation>, sqlx::Error> {
    sqlx::query_file_as!(
        Automation,
        "queries/automations/automations/set_enabled.sql",
        id,
        enabled,
    )
    .fetch_optional(executor)
    .await
}

/// Deletes a rule and its runs (cascade).
pub async fn delete(executor: impl PgExecutor<'_>, id: Uuid) -> Result<u64, sqlx::Error> {
    let result = sqlx::query_file!("queries/automations/automations/delete.sql", id)
        .execute(executor)
        .await?;
    Ok(result.rows_affected())
}

/// Counts a group's rules. The caller holds the group lock.
pub async fn count(connection: &mut PgConnection, group_id: Uuid) -> Result<i64, sqlx::Error> {
    sqlx::query_file_scalar!("queries/automations/automations/count.sql", group_id)
        .fetch_one(connection)
        .await
}

fn encode<T: Serialize>(value: T) -> Result<Value, sqlx::Error> {
    serde_json::to_value(value).map_err(|error| sqlx::Error::Encode(Box::new(error)))
}

/// Turns a duplicate name into `409`; other errors pass through.
pub fn write_error(error: sqlx::Error) -> AppError {
    if crate::db::is_unique_violation(&error, NAME_UNIQUE_INDEX) {
        AppError::conflict("An automation with this name already exists in the group.")
    } else {
        error.into()
    }
}
