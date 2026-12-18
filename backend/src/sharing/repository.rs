//! Postgres is the source of truth. The `shares` table stores only a token hash
//! for links, and every lookup filters on revocation and expiry. Resource
//! liveness is a separate database function because shares are polymorphic.

mod list;

pub use list::list;

use serde_json::Value;
use sqlx::{PgExecutor, types::Json};
use uuid::Uuid;

use super::model::{NewShare, Share, ShareKind, ShareResourceType};

pub async fn insert(
    executor: impl PgExecutor<'_>,
    new: &NewShare<'_>,
) -> Result<Share, sqlx::Error> {
    sqlx::query_file_as!(
        Share,
        "queries/sharing/insert.sql",
        new.kind as ShareKind,
        new.resource_type as ShareResourceType,
        new.resource_id,
        new.token_hash,
        new.grantee_id,
        new.expires_at,
        new.created_by,
        new.details,
    )
    .fetch_one(executor)
    .await
}

pub async fn find_active_link(
    executor: impl PgExecutor<'_>,
    token_hash: &[u8],
) -> Result<Option<Share>, sqlx::Error> {
    sqlx::query_file_as!(Share, "queries/sharing/find_active_link.sql", token_hash,)
        .fetch_optional(executor)
        .await
}

pub async fn find_active_grant(
    executor: impl PgExecutor<'_>,
    grantee_id: Uuid,
    resource_type: ShareResourceType,
    resource_id: Uuid,
) -> Result<Option<Share>, sqlx::Error> {
    sqlx::query_file_as!(
        Share,
        "queries/sharing/find_active_grant.sql",
        grantee_id,
        resource_type as ShareResourceType,
        resource_id,
    )
    .fetch_optional(executor)
    .await
}

pub async fn find(executor: impl PgExecutor<'_>, id: Uuid) -> Result<Option<Share>, sqlx::Error> {
    sqlx::query_file_as!(Share, "queries/sharing/find.sql", id,)
        .fetch_optional(executor)
        .await
}

/// Revokes one active share and returns the row so the caller can invalidate
/// its cache key after the transaction commits.
pub async fn revoke(executor: impl PgExecutor<'_>, id: Uuid) -> Result<Option<Share>, sqlx::Error> {
    sqlx::query_file_as!(Share, "queries/sharing/revoke.sql", id,)
        .fetch_optional(executor)
        .await
}

/// Rechecks Postgres on every view, so a stale Redis entry cannot keep a
/// revoked or expired share usable even if its invalidation was lost.
pub async fn is_active(executor: impl PgExecutor<'_>, id: Uuid) -> Result<bool, sqlx::Error> {
    sqlx::query_file_scalar!("queries/sharing/is_active.sql", id,)
        .fetch_one(executor)
        .await
}

pub async fn mark_used(executor: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/sharing/mark_used.sql", id)
        .execute(executor)
        .await?;
    Ok(())
}

/// Membership-free liveness check: the resource and every archived ancestor
/// must still be live. Used after a link or grant has been resolved.
pub async fn resource_is_live(
    executor: impl PgExecutor<'_>,
    resource_type: ShareResourceType,
    resource_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/sharing/resource_is_live.sql",
        resource_type as ShareResourceType,
        resource_id,
    )
    .fetch_one(executor)
    .await
}
