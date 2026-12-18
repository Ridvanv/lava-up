use serde::Serialize;
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::lavaup::live::v1::__buffa::oneof::event_envelope::Payload;

/// Why a notification exists. Stored as a Postgres enum, sent as the stable
/// `notification_kind` in the `.proto`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ToSchema, Serialize, sqlx::Type)]
#[sqlx(
    type_name = "notifications.notification_kind",
    rename_all = "snake_case"
)]
#[serde(rename_all = "snake_case")]
pub enum NotificationKind {
    TaskAssigned,
    TaskStatusChanged,
    CommentCreated,
    MentionCreated,
    SprintStarted,
    SprintCompleted,
    ChecklistItemAssigned,
    RecurringOccurrenceCreated,
    TimerReminder,
    AutomationTriggered,
}

impl NotificationKind {
    /// The `.proto` enum value, read by the RPC conversion.
    pub const fn rpc_value(self) -> i32 {
        match self {
            Self::TaskAssigned => 1,
            Self::TaskStatusChanged => 2,
            Self::CommentCreated => 3,
            Self::MentionCreated => 4,
            Self::SprintStarted => 5,
            Self::SprintCompleted => 6,
            Self::ChecklistItemAssigned => 7,
            Self::RecurringOccurrenceCreated => 8,
            Self::TimerReminder => 9,
            Self::AutomationTriggered => 10,
        }
    }
}

/// A stored notification (read model; the write side uses [`NewNotification`]).
#[derive(Debug, Clone)]
pub struct Notification {
    pub id: Uuid,
    pub user_id: Uuid,
    pub workspace_id: Uuid,
    pub kind: NotificationKind,
    pub resource_type: String,
    pub resource_id: Uuid,
    pub actor_id: Option<Uuid>,
    pub title: String,
    pub body: Option<String>,
    pub created_at: OffsetDateTime,
    pub read_at: Option<OffsetDateTime>,
}

/// What a domain change asks the notification service to store.
#[derive(Debug, Clone)]
pub struct NewNotification {
    pub user_id: Uuid,
    pub workspace_id: Uuid,
    pub kind: NotificationKind,
    pub resource_type: &'static str,
    pub resource_id: Uuid,
    pub actor_id: Option<Uuid>,
    pub title: String,
    pub body: Option<String>,
}

impl NewNotification {
    /// Builds a notification about a task and its workspace.
    pub fn task(
        user_id: Uuid,
        workspace_id: Uuid,
        task_id: Uuid,
        kind: NotificationKind,
        actor_id: Uuid,
        title: impl Into<String>,
    ) -> Self {
        Self {
            user_id,
            workspace_id,
            kind,
            resource_type: "task",
            resource_id: task_id,
            actor_id: Some(actor_id),
            title: title.into(),
            body: None,
        }
    }

    /// Builds a task notification caused by a background job, not a person.
    pub fn system_task(
        user_id: Uuid,
        workspace_id: Uuid,
        task_id: Uuid,
        kind: NotificationKind,
        title: impl Into<String>,
    ) -> Self {
        Self {
            user_id,
            workspace_id,
            kind,
            resource_type: "task",
            resource_id: task_id,
            actor_id: None,
            title: title.into(),
            body: None,
        }
    }
}

/// A typed event ready for fan-out. Recipients are resolved from Postgres before
/// publish, so authorization is never delegated to the browser.
#[derive(Debug, Clone)]
pub struct LiveEvent {
    pub id: Uuid,
    pub occurred_at: OffsetDateTime,
    pub recipients: Vec<Uuid>,
    /// Notification id to use as the replay cursor, when this event is one.
    pub cursor: Option<Uuid>,
    pub payload: Payload,
}

#[cfg(test)]
mod tests {
    use super::NotificationKind;

    #[test]
    fn rpc_values_match_the_proto() {
        assert_eq!(NotificationKind::TaskAssigned.rpc_value(), 1);
        assert_eq!(NotificationKind::TimerReminder.rpc_value(), 9);
    }
}
