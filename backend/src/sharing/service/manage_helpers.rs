//! Audit helpers shared by link and grant management commands.

use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    audit::{self, AuditAction, AuditContext, NewAuditEvent},
    error::{AppError, AppResult},
    sharing::model::{ShareDetails, ShareTarget},
};

pub(super) fn details_value(target: &ShareTarget, grantee_id: Option<Uuid>) -> AppResult<Value> {
    let mut value = serde_json::to_value(ShareDetails::new(target))
        .map_err(|error| AppError::Internal(error.into()))?;
    if let Some(grantee_id) = grantee_id {
        value["grantee_id"] = json!(grantee_id);
    }
    Ok(value)
}

pub(super) async fn record(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    context: AuditContext,
    action: AuditAction,
    target: &ShareTarget,
    details: Value,
) -> AppResult<()> {
    let mut event = match target.group_id {
        Some(group_id) => NewAuditEvent::for_group(context, action, target.workspace_id, group_id),
        None => NewAuditEvent::for_workspace(context, action, target.workspace_id),
    };
    if let Some(grantee) = details
        .get("grantee_id")
        .and_then(Value::as_str)
        .and_then(|id| Uuid::parse_str(id).ok())
    {
        event = event.with_target_user(grantee);
    }
    let event = event.with_details(details);
    audit::repository::record(&mut **tx, &event).await?;
    Ok(())
}
