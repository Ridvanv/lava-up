//! Creating, resolving, revoking and cleaning up sessions.

use std::net::IpAddr;

use ipnet::IpNet;
use serde::{Deserialize, Serialize};
use sqlx::{PgExecutor, postgres::types::PgInterval};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{auth::model::ClientKind, users::model::Role};

pub struct NewSession<'a> {
    pub family_id: Uuid,
    pub user_id: Uuid,
    pub client: ClientKind,
    pub token_hash: &'a [u8],
    pub csrf_token_hash: &'a [u8],
    pub refresh_token_hash: &'a [u8],
    pub ip: Option<IpAddr>,
    pub user_agent: Option<&'a str>,
    pub access_ttl: PgInterval,
    pub refresh_ttl: PgInterval,
    /// `None` starts a new family that ends `max_lifetime` from now;
    /// `Some` keeps the deadline of the family being refreshed.
    pub family_expires_at: Option<OffsetDateTime>,
    pub max_lifetime: PgInterval,
}

/// The stored session: its id and when its access and refresh tokens expire.
pub struct CreatedSession {
    pub id: Uuid,
    pub expires_at: OffsetDateTime,
    pub refresh_expires_at: OffsetDateTime,
}

/// Inserts a session. Expiries are capped by the family deadline, so refreshing
/// can never extend a login beyond its maximum lifetime.
pub async fn create_session(
    executor: impl PgExecutor<'_>,
    session: NewSession<'_>,
) -> Result<CreatedSession, sqlx::Error> {
    sqlx::query_file_as!(
        CreatedSession,
        "queries/auth/sessions/create_session.sql",
        session.family_id,
        session.user_id,
        session.token_hash,
        session.csrf_token_hash,
        session.refresh_token_hash,
        session.ip.map(IpNet::from),
        session.user_agent,
        session.access_ttl,
        session.family_expires_at,
        session.max_lifetime,
        session.refresh_ttl,
        session.client as ClientKind,
    )
    .fetch_one(executor)
    .await
}

/// A valid access session joined with its (active) user. Cached briefly, so it
/// carries its own expiry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveSession {
    pub session_id: Uuid,
    pub family_id: Uuid,
    pub user_id: Uuid,
    pub client: ClientKind,
    pub csrf_token_hash: Vec<u8>,
    #[serde(with = "time::serde::rfc3339")]
    pub expires_at: OffsetDateTime,
    pub email: String,
    pub display_name: String,
    pub role: Role,
}

/// Finds a session that is not revoked or expired and whose user is still active.
pub async fn find_active_session(
    executor: impl PgExecutor<'_>,
    token_hash: &[u8],
) -> Result<Option<ActiveSession>, sqlx::Error> {
    sqlx::query_file_as!(
        ActiveSession,
        "queries/auth/sessions/find_active_session.sql",
        token_hash,
    )
    .fetch_optional(executor)
    .await
}

/// Revokes every still-active session of one login (logout).
/// Returns the access-token hashes of the revoked sessions (for cache invalidation).
pub async fn revoke_family(
    executor: impl PgExecutor<'_>,
    family_id: Uuid,
) -> Result<Vec<Vec<u8>>, sqlx::Error> {
    sqlx::query_file_scalar!("queries/auth/sessions/revoke_family.sql", family_id)
        .fetch_all(executor)
        .await
}

/// Revokes every active session of a user, optionally keeping one login (the caller's).
/// Returns the access-token hashes of the revoked sessions (for cache invalidation).
pub async fn revoke_all_sessions(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
    except_family: Option<Uuid>,
) -> Result<Vec<Vec<u8>>, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/auth/sessions/revoke_all_sessions.sql",
        user_id,
        except_family,
    )
    .fetch_all(executor)
    .await
}

/// Access-token hashes of a user's sessions that may still be cached.
pub async fn active_token_hashes(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
) -> Result<Vec<Vec<u8>>, sqlx::Error> {
    sqlx::query_file_scalar!("queries/auth/sessions/active_token_hashes.sql", user_id,)
        .fetch_all(executor)
        .await
}

/// Deletes up to `batch_size` sessions whose refresh token expired more than
/// `grace_period` ago: they can no longer be used or help detect token reuse.
/// Small batches keep locks short; call repeatedly until it returns less than `batch_size`.
pub async fn delete_stale_sessions(
    executor: impl PgExecutor<'_>,
    grace_period: PgInterval,
    batch_size: i64,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query_file!(
        "queries/auth/sessions/delete_stale_sessions.sql",
        grace_period,
        batch_size,
    )
    .execute(executor)
    .await?;
    Ok(result.rows_affected())
}
