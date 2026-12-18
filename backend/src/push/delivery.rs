//! Sending one notification to the recipient's active devices.

use sqlx::PgPool;

use crate::{
    integrations::fcm::{FcmProvider, PushMessage, SendOutcome},
    live::model::{Notification, NotificationKind},
};

use super::repository;

/// The approved push subset; every other kind stays in-app only.
pub(super) fn is_high_value(kind: NotificationKind) -> bool {
    matches!(
        kind,
        NotificationKind::TaskAssigned
            | NotificationKind::MentionCreated
            | NotificationKind::ChecklistItemAssigned
    )
}

pub(super) async fn deliver(
    db: &PgPool,
    provider: &FcmProvider,
    notification: &Notification,
) -> anyhow::Result<()> {
    let devices = repository::active_devices_for_push(db, notification.user_id).await?;
    for device in devices {
        let message = PushMessage {
            token: device.token,
            data: payload_data(notification),
        };
        match provider.send(message).await {
            SendOutcome::Sent => {
                if let Err(error) = repository::touch_device(db, device.id).await {
                    tracing::warn!(error = %error, device_id = %device.id, "push device touch failed");
                }
            }
            SendOutcome::InvalidToken => {
                tracing::info!(device_id = %device.id, user_id = %notification.user_id, "invalid push token; invalidated");
                if let Err(error) = repository::invalidate_device(db, device.id).await {
                    tracing::warn!(error = %error, device_id = %device.id, "push device invalidation failed");
                }
            }
            SendOutcome::Failed => {
                tracing::warn!(device_id = %device.id, user_id = %notification.user_id, "push provider send failed");
            }
        }
    }
    Ok(())
}

fn kind_name(kind: NotificationKind) -> &'static str {
    match kind {
        NotificationKind::TaskAssigned => "task_assigned",
        NotificationKind::TaskStatusChanged => "task_status_changed",
        NotificationKind::CommentCreated => "comment_created",
        NotificationKind::MentionCreated => "mention_created",
        NotificationKind::SprintStarted => "sprint_started",
        NotificationKind::SprintCompleted => "sprint_completed",
        NotificationKind::ChecklistItemAssigned => "checklist_item_assigned",
        NotificationKind::RecurringOccurrenceCreated => "recurring_occurrence_created",
        NotificationKind::TimerReminder => "timer_reminder",
        NotificationKind::AutomationTriggered => "automation_triggered",
    }
}

/// Data-only payload: identifiers, never titles or bodies. The app fetches
/// details over authenticated REST.
fn payload_data(notification: &Notification) -> Vec<(String, String)> {
    let mut data = vec![
        ("notification_id".into(), notification.id.to_string()),
        ("kind".into(), kind_name(notification.kind).into()),
        ("workspace_id".into(), notification.workspace_id.to_string()),
        ("resource_type".into(), notification.resource_type.clone()),
        ("resource_id".into(), notification.resource_id.to_string()),
    ];
    if let Some(actor_id) = notification.actor_id {
        data.push(("actor_id".into(), actor_id.to_string()));
    }
    data
}
