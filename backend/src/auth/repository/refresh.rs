//! Refresh-token lookup and rotation bookkeeping.

use sqlx::PgExecutor;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::auth::model::ClientKind;

/// How long after a rotation a second use of the old refresh token is treated as
/// a harmless race (two tabs refreshing at once) instead of token theft.
pub const ROTATION_GRACE_SECONDS: f64 = 30.0;

/// Everything the refresh flow needs to decide what to do with a refresh token.
pub struct RefreshCandidate {
    pub session_id: Uuid,
    pub family_id: Uuid,
    pub user_id: Uuid,
    pub client: ClientKind,
    pub csrf_token_hash: Vec<u8>,
    pub family_expires_at: OffsetDateTime,
    /// The token was already exchanged for a newer one.
    pub replaced: bool,
    /// The exchange happened within the rotation grace period.
    pub replaced_recently: bool,
    /// Not revoked, refresh token and family not expired, user still active.
    pub usable: bool,
}

/// Looks up a refresh token and locks its row, so concurrent refreshes of the
/// same token run one after another instead of both succeeding.
pub async fn find_refresh_candidate(
    executor: impl PgExecutor<'_>,
    refresh_token_hash: &[u8],
) -> Result<Option<RefreshCandidate>, sqlx::Error> {
    sqlx::query_file_as!(
        RefreshCandidate,
        "queries/auth/refresh/find_refresh_candidate.sql",
        refresh_token_hash,
        ROTATION_GRACE_SECONDS,
    )
    .fetch_optional(executor)
    .await
}

/// Retires a session that was exchanged for `replacement_id`.
/// Returns its access-token hash (for cache invalidation).
pub async fn mark_replaced(
    executor: impl PgExecutor<'_>,
    session_id: Uuid,
    replacement_id: Uuid,
) -> Result<Vec<u8>, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/auth/refresh/mark_replaced.sql",
        session_id,
        replacement_id,
    )
    .fetch_one(executor)
    .await
}
