//! Response bodies for watchers and the activity history.

use serde::Serialize;
use serde_json::Value;
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::tasks::{
    model::ActivityKind,
    repository::{activity::ActivityEntry, watchers::Watcher},
};

#[derive(Serialize, ToSchema)]
pub struct WatcherResponse {
    pub user_id: Uuid,
    pub display_name: String,
    #[serde(with = "time::serde::rfc3339")]
    pub added_at: OffsetDateTime,
}

impl From<Watcher> for WatcherResponse {
    fn from(watcher: Watcher) -> Self {
        Self {
            user_id: watcher.user_id,
            display_name: watcher.display_name,
            added_at: watcher.added_at,
        }
    }
}

/// One entry of a task's history.
#[derive(Serialize, ToSchema)]
pub struct ActivityResponse {
    pub id: Uuid,
    pub kind: ActivityKind,
    /// Who made the change; `null` for the system.
    pub actor: Option<ActorResponse>,
    #[serde(with = "time::serde::rfc3339")]
    pub occurred_at: OffsetDateTime,
    /// Kind-specific facts, e.g. `{"from": ..., "to": ...}`; subtasks that
    /// changed with their parent carry `with_parent`.
    #[schema(value_type = Object)]
    pub details: Value,
}

#[derive(Serialize, ToSchema)]
pub struct ActorResponse {
    pub user_id: Uuid,
    pub display_name: String,
}

impl From<ActivityEntry> for ActivityResponse {
    fn from(entry: ActivityEntry) -> Self {
        let actor = entry
            .actor_id
            .zip(entry.actor_name)
            .map(|(user_id, display_name)| ActorResponse {
                user_id,
                display_name,
            });
        Self {
            id: entry.id,
            kind: entry.kind,
            actor,
            occurred_at: entry.occurred_at,
            details: entry.details,
        }
    }
}
