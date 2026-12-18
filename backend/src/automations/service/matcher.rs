//! Does one activity row fire one rule?

use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    automations::{
        config::{StatusSelector, Trigger},
        repository::activity::ActivitySource,
    },
    statuses,
    tasks::model::{ActivityKind, Task},
};

pub(super) async fn matches(
    db: &PgPool,
    trigger: &Trigger,
    activity: &ActivitySource,
    task: &Task,
) -> bool {
    match trigger {
        Trigger::TaskCreated => activity.kind == ActivityKind::Created,
        Trigger::AssigneeAdded => activity.kind == ActivityKind::AssigneeAdded,
        Trigger::PriorityChanged => activity.kind == ActivityKind::PriorityChanged,
        Trigger::TagAdded => activity.kind == ActivityKind::TagAdded,
        Trigger::ChecklistCompleted => activity.kind == ActivityKind::ChecklistItemCompleted,
        Trigger::CustomFieldChanged { field_id } => {
            activity.kind == ActivityKind::FieldChanged
                && field_id.is_none_or(|id| id_of(&activity.details, "field_id") == Some(id))
        }
        Trigger::DueDateReached { offset_days } => {
            activity.kind == ActivityKind::DueDateReached
                && integer_of(&activity.details, "offset_days") == Some(i64::from(*offset_days))
        }
        Trigger::StatusChanged { from, to } => {
            if activity.kind != ActivityKind::StatusChanged {
                return false;
            }
            selector_matches(db, task.group_id, from, id_of(&activity.details, "from")).await
                && selector_matches(db, task.group_id, to, id_of(&activity.details, "to")).await
        }
    }
}

async fn selector_matches(
    db: &PgPool,
    group_id: Uuid,
    selector: &Option<StatusSelector>,
    status_id: Option<Uuid>,
) -> bool {
    let Some(selector) = selector else {
        return true;
    };
    let Some(status_id) = status_id else {
        return false;
    };
    match selector {
        StatusSelector::Status {
            status_id: expected,
        } => *expected == status_id,
        StatusSelector::Category { category } => statuses::repository::find(db, status_id)
            .await
            .ok()
            .flatten()
            .is_some_and(|status| status.group_id == group_id && status.category == *category),
    }
}

fn id_of(details: &serde_json::Value, field: &str) -> Option<Uuid> {
    details
        .get(field)
        .and_then(serde_json::Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok())
}

fn integer_of(details: &serde_json::Value, field: &str) -> Option<i64> {
    details.get(field).and_then(serde_json::Value::as_i64)
}
