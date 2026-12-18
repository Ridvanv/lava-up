//! Checks that referenced ids name real, active objects of the rule's group.

use sqlx::PgConnection;
use uuid::Uuid;

use super::FieldComparison;
use crate::{
    error::{AppError, AppResult},
    statuses,
    tasks::{
        fields::{model::FieldKind, repository as field_rows, value::FieldValue},
        model::PlainFieldValue,
    },
    users::{self, model::UserStatus},
};

pub(super) async fn ensure_status(
    connection: &mut PgConnection,
    group_id: Uuid,
    id: Uuid,
    active: bool,
) -> AppResult<()> {
    let status = statuses::repository::find(&mut *connection, id)
        .await?
        .ok_or_else(|| AppError::field("actions", "unknown status"))?;
    if status.group_id != group_id || (active && status.is_archived()) {
        return Err(AppError::field(
            "actions",
            "status must be an active status of the group",
        ));
    }
    Ok(())
}

pub(super) async fn ensure_field(
    connection: &mut PgConnection,
    group_id: Uuid,
    id: Uuid,
    comparison: Option<FieldComparison>,
    value: Option<&PlainFieldValue>,
) -> AppResult<FieldKind> {
    let row = field_rows::fields::find(&mut *connection, id)
        .await?
        .ok_or_else(|| AppError::field("actions", "unknown custom field"))?;
    if row.group_id != group_id || row.archived_at.is_some() {
        return Err(AppError::field(
            "actions",
            "field must be an active field of the group",
        ));
    }
    if let Some(value) = value {
        parse_value(row.kind, value)?;
    }
    if comparison.is_some_and(|op| op != FieldComparison::Equals)
        && !matches!(row.kind, FieldKind::Number | FieldKind::Date)
    {
        return Err(AppError::field(
            "conditions",
            "greater/less comparisons need a number or date field",
        ));
    }
    Ok(row.kind)
}

pub(super) fn parse_value(kind: FieldKind, value: &PlainFieldValue) -> AppResult<()> {
    let raw = serde_json::to_value(value).map_err(|error| AppError::Internal(error.into()))?;
    FieldValue::parse(kind, &raw).map_err(|message| AppError::field("actions", message))?;
    Ok(())
}

pub(super) async fn ensure_user(connection: &mut PgConnection, id: Uuid) -> AppResult<()> {
    match users::repository::find_by_id(&mut *connection, id).await? {
        Some(user) if user.status != UserStatus::Deactivated => Ok(()),
        _ => Err(AppError::field("actions", "unknown or deactivated user")),
    }
}
