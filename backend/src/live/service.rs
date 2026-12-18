//! Notification reads and writes. REST is the source of truth for all of them.

use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    error::AppResult,
    live::{
        hub::EventHub,
        model::{LiveEvent, NewNotification, Notification},
        repository,
    },
    pagination::PageRequest,
    push::PushService,
};

#[derive(Clone)]
pub struct NotificationService {
    pub(super) db: PgPool,
    pub(super) hub: EventHub,
    pub(super) push: PushService,
}

impl NotificationService {
    pub fn new(db: PgPool, hub: EventHub, push: PushService) -> Self {
        Self { db, hub, push }
    }

    pub(crate) fn db(&self) -> &PgPool {
        &self.db
    }

    /// One page of the user's notifications, newest first.
    pub async fn list(&self, user_id: Uuid, page: PageRequest) -> AppResult<Vec<Notification>> {
        Ok(repository::list(&self.db, user_id, page).await?)
    }

    /// The unread badge value.
    pub async fn unread_count(&self, user_id: Uuid) -> AppResult<i64> {
        Ok(repository::unread_count(&self.db, user_id).await?)
    }

    /// Idempotent: marking an already-read notification changes nothing.
    pub async fn mark_read(&self, user_id: Uuid, id: Uuid) -> AppResult<bool> {
        Ok(repository::mark_read(&self.db, user_id, id).await?)
    }

    /// Marks everything the user has not read yet.
    pub async fn mark_all_read(&self, user_id: Uuid) -> AppResult<u64> {
        Ok(repository::mark_all_read(&self.db, user_id).await?)
    }

    /// Still-stored notifications for a reconnect, oldest first.
    pub async fn replay(&self, user_id: Uuid, cursor: Uuid) -> AppResult<Vec<Notification>> {
        Ok(repository::after(&self.db, user_id, cursor, REPLAY_LIMIT).await?)
    }

    /// Stores one notification and fans out its typed event.
    pub(super) async fn notify(&self, new: NewNotification) -> AppResult<Notification> {
        let notification = repository::insert(&self.db, &new).await?;
        let payload = notification_payload(&notification);
        self.hub
            .publish(LiveEvent {
                id: Uuid::now_v7(),
                occurred_at: notification.created_at,
                recipients: vec![notification.user_id],
                cursor: Some(notification.id),
                payload,
            })
            .await;
        self.push.spawn_delivery(notification.clone());
        Ok(notification)
    }
}

/// At most this many notifications are replayed on one reconnect.
pub(super) const REPLAY_LIMIT: i64 = 100;

/// Turns a stored row into the same event that was sent when it was created.
pub(super) fn notification_payload(
    notification: &Notification,
) -> crate::lavaup::live::v1::__buffa::oneof::event_envelope::Payload {
    use crate::lavaup::live::v1::{__buffa::oneof::event_envelope::Payload, NotificationEvent};

    Payload::Notification(Box::new(NotificationEvent {
        id: notification.id.to_string(),
        kind: notification.kind.rpc_value().into(),
        workspace_id: notification.workspace_id.to_string(),
        task_id: (notification.resource_type == "task")
            .then(|| notification.resource_id.to_string()),
        sprint_id: (notification.resource_type == "sprint")
            .then(|| notification.resource_id.to_string()),
        actor_id: notification.actor_id.map(|id| id.to_string()),
        title: notification.title.clone(),
        body: notification.body.clone().unwrap_or_default(),
        created_at: format_rfc3339(notification.created_at),
        ..Default::default()
    }))
}

/// One timestamp format for REST and RPC. UTC with an explicit `Z`.
pub(super) fn format_rfc3339(value: OffsetDateTime) -> String {
    use time::format_description::well_known::Rfc3339;
    value
        .format(&Rfc3339)
        .unwrap_or_else(|_| "1970-01-01T00:00:00Z".into())
}

#[cfg(test)]
mod tests {
    use time::OffsetDateTime;

    use super::format_rfc3339;

    #[test]
    fn timestamps_are_utc() {
        assert_eq!(
            format_rfc3339(OffsetDateTime::UNIX_EPOCH),
            "1970-01-01T00:00:00Z"
        );
    }
}
