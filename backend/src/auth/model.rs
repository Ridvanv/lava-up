//! Auth domain types shared by the repository, service and HTTP layers.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Which transport a session (or a pending login) belongs to. A token only works
/// on its own transport, so a native token can't be replayed as a cookie and a
/// cookie session can't skip CSRF by being sent as a bearer token.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[sqlx(type_name = "auth.session_client", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum ClientKind {
    /// Browser: cookies plus the CSRF header.
    Web,
    /// Native app: `Authorization: Bearer <token>`.
    Native,
}
