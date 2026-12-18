//! The database stores typed Postgres enums and only a hash of a public-link
//! token. A share always names exactly one resource; the raw token is shown
//! once at creation and never persisted or logged.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::types::Json;
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

/// A resource that can be shared. Polymorphic by design: no child table gets
/// a nullable share id, and each access rechecks the resource and its ancestors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[sqlx(type_name = "sharing.share_resource_type", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum ShareResourceType {
    Workspace,
    Group,
    Task,
    Doc,
    DocPage,
    Sprint,
}

impl ShareResourceType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Workspace => "workspace",
            Self::Group => "group",
            Self::Task => "task",
            Self::Doc => "doc",
            Self::DocPage => "doc_page",
            Self::Sprint => "sprint",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[sqlx(type_name = "sharing.share_kind", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum ShareKind {
    Link,
    Grant,
}

/// Both weeks use the same read-only scope. Writes stay on the normal
/// authenticated, CSRF-checked REST path.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[sqlx(type_name = "sharing.share_scope", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum ShareScope {
    View,
}

/// Values for one insert into `shares`. Grouped so the SQL function stays small.
#[derive(Debug, Clone, Copy)]
pub struct NewShare<'a> {
    pub kind: ShareKind,
    pub resource_type: ShareResourceType,
    pub resource_id: Uuid,
    pub token_hash: Option<&'a [u8]>,
    pub grantee_id: Option<Uuid>,
    pub expires_at: Option<OffsetDateTime>,
    pub created_by: Uuid,
    pub details: &'a Value,
}

/// One row from `shares`. `token_hash` is internal and never serialized.
#[derive(Debug, Clone)]
pub struct Share {
    pub id: Uuid,
    pub kind: ShareKind,
    pub resource_type: ShareResourceType,
    pub resource_id: Uuid,
    pub token_hash: Option<Vec<u8>>,
    pub grantee_id: Option<Uuid>,
    pub scope: ShareScope,
    pub expires_at: Option<OffsetDateTime>,
    pub revoked_at: Option<OffsetDateTime>,
    pub created_by: Uuid,
    pub created_at: OffsetDateTime,
    pub last_used_at: Option<OffsetDateTime>,
    /// Validated JSON object carrying the audit context.
    pub details: Json<Value>,
}

/// The cached part of a share. Resource liveness is always checked in Postgres,
/// so a cache entry cannot make an archived or deleted resource visible.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedShare {
    pub id: Uuid,
    pub kind: ShareKind,
    pub resource_type: ShareResourceType,
    pub resource_id: Uuid,
    pub scope: ShareScope,
    pub expires_at: Option<OffsetDateTime>,
}

impl From<&Share> for CachedShare {
    fn from(share: &Share) -> Self {
        Self {
            id: share.id,
            kind: share.kind,
            resource_type: share.resource_type,
            resource_id: share.resource_id,
            scope: share.scope,
            expires_at: share.expires_at,
        }
    }
}

/// What the creator must be able to see, and what the audit entry records.
#[derive(Debug, Clone)]
pub struct ShareTarget {
    pub resource_type: ShareResourceType,
    pub resource_id: Uuid,
    pub workspace_id: Uuid,
    pub group_id: Option<Uuid>,
    pub title: String,
}

/// Validated `jsonb` attached to a share for the audit log.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct ShareDetails {
    pub resource_type: String,
    pub resource_id: Option<Uuid>,
    pub workspace_id: Option<Uuid>,
    pub group_id: Option<Uuid>,
}

impl ShareDetails {
    pub fn new(target: &ShareTarget) -> Self {
        Self {
            resource_type: target.resource_type.as_str().into(),
            resource_id: Some(target.resource_id),
            workspace_id: Some(target.workspace_id),
            group_id: target.group_id,
        }
    }

    pub fn from_value(value: &Value) -> Self {
        serde_json::from_value(value.clone()).unwrap_or_default()
    }
}

/// A share plus the grantee's email, for the authenticated management list.
#[derive(Debug, Clone)]
pub struct ShareListing {
    pub share: Share,
    pub grantee_email: Option<String>,
}
