//! REST DTOs for stored notifications.

use serde::Serialize;
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    live::model::{Notification, NotificationKind},
    pagination::PageQuery,
};

/// Query for `GET /api/v1/notifications`.
pub type NotificationQuery = PageQuery;

/// One stored notification.
#[derive(Debug, Serialize, ToSchema)]
pub struct NotificationResponse {
    pub id: Uuid,
    pub kind: NotificationKind,
    pub workspace_id: Uuid,
    pub resource_type: String,
    pub resource_id: Uuid,
    pub actor_id: Option<Uuid>,
    pub title: String,
    pub body: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339::option")]
    pub read_at: Option<OffsetDateTime>,
}

impl From<Notification> for NotificationResponse {
    fn from(notification: Notification) -> Self {
        Self {
            id: notification.id,
            kind: notification.kind,
            workspace_id: notification.workspace_id,
            resource_type: notification.resource_type,
            resource_id: notification.resource_id,
            actor_id: notification.actor_id,
            title: notification.title,
            body: notification.body,
            created_at: notification.created_at,
            read_at: notification.read_at,
        }
    }
}

/// `GET /api/v1/notifications/unread-count`.
#[derive(Debug, Serialize, ToSchema)]
pub struct UnreadCountResponse {
    /// Number of notifications the caller has not read yet.
    pub unread: i64,
}
