//! SQL for the audit log. Insert-only; the table rejects updates and deletes.

use ipnet::IpNet;
use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::{AuditAction, AuditEvent, NewAuditEvent};
use crate::pagination::PageRequest;

/// Records an event. Call it inside the transaction that makes the change, so
/// the change and its audit entry are committed (or rolled back) together.
pub async fn record(
    executor: impl PgExecutor<'_>,
    event: &NewAuditEvent,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/audit/record.sql",
        event.action as AuditAction,
        event.context.actor_id,
        event.target_user_id,
        event.workspace_id,
        event.group_id,
        event.context.ip.map(IpNet::from),
        event.details,
    )
    .execute(executor)
    .await?;
    Ok(())
}

/// Narrows a listing to events about one user (as actor or target), one
/// workspace, one group and/or one action.
#[derive(Debug, Default)]
pub struct AuditFilter {
    pub user_id: Option<Uuid>,
    pub workspace_id: Option<Uuid>,
    pub group_id: Option<Uuid>,
    pub action: Option<AuditAction>,
}

/// Newest first (UUIDv7 ids are time-ordered), after the cursor. Fetches one
/// extra row so the caller can tell whether another page exists.
pub async fn list(
    executor: impl PgExecutor<'_>,
    filter: &AuditFilter,
    page: PageRequest,
) -> Result<Vec<AuditEvent>, sqlx::Error> {
    sqlx::query_file_as!(
        AuditEvent,
        "queries/audit/list.sql",
        page.after,
        filter.user_id,
        filter.workspace_id,
        filter.action as Option<AuditAction>,
        page.fetch_limit(),
        filter.group_id,
    )
    .fetch_all(executor)
    .await
}
