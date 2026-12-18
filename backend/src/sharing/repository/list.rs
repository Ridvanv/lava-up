//! Listing shares for one resource, with grantee emails for management views.

use serde_json::Value;
use sqlx::{PgExecutor, types::Json};
use uuid::Uuid;

use crate::sharing::model::{Share, ShareKind, ShareListing, ShareResourceType, ShareScope};

/// Flat row shape; the domain listing wraps a `Share` plus a grantee email.
struct Row {
    id: Uuid,
    kind: ShareKind,
    resource_type: ShareResourceType,
    resource_id: Uuid,
    token_hash: Option<Vec<u8>>,
    grantee_id: Option<Uuid>,
    scope: ShareScope,
    expires_at: Option<time::OffsetDateTime>,
    revoked_at: Option<time::OffsetDateTime>,
    created_by: Uuid,
    created_at: time::OffsetDateTime,
    last_used_at: Option<time::OffsetDateTime>,
    details: Json<Value>,
    grantee_email: Option<String>,
}

impl From<Row> for ShareListing {
    fn from(row: Row) -> Self {
        Self {
            share: Share {
                id: row.id,
                kind: row.kind,
                resource_type: row.resource_type,
                resource_id: row.resource_id,
                token_hash: row.token_hash,
                grantee_id: row.grantee_id,
                scope: row.scope,
                expires_at: row.expires_at,
                revoked_at: row.revoked_at,
                created_by: row.created_by,
                created_at: row.created_at,
                last_used_at: row.last_used_at,
                details: row.details,
            },
            grantee_email: row.grantee_email,
        }
    }
}

pub async fn list(
    executor: impl PgExecutor<'_>,
    resource_type: ShareResourceType,
    resource_id: Uuid,
) -> Result<Vec<ShareListing>, sqlx::Error> {
    let rows = sqlx::query_file_as!(
        Row,
        "queries/sharing/list/list.sql",
        resource_type as ShareResourceType,
        resource_id,
    )
    .fetch_all(executor)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}
