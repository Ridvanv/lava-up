//! Persisted rows for automations and their runs.

use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use super::config::{Action, Condition, Trigger};

/// Most rules one group may hold. Also enforced by a database trigger.
pub const MAX_AUTOMATIONS_PER_GROUP: i64 = 50;

/// One group rule. Configurations are written only from the typed enums.
#[derive(Debug, Clone)]
pub struct Automation {
    pub id: Uuid,
    pub group_id: Uuid,
    pub name: String,
    pub enabled: bool,
    pub trigger: Json<Trigger>,
    pub conditions: Json<Vec<Condition>>,
    pub actions: Json<Vec<Action>>,
    /// Highest activity id this rule has processed.
    pub checkpoint: Option<Uuid>,
    pub version: i32,
    pub created_by: Option<Uuid>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

impl Automation {
    pub fn config(&self) -> (Trigger, Vec<Condition>, Vec<Action>) {
        (
            (*self.trigger).clone(),
            (*self.conditions).clone(),
            (*self.actions).clone(),
        )
    }
}

/// What happened to one attempted rule execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[sqlx(
    type_name = "automations.automation_outcome",
    rename_all = "snake_case"
)]
#[serde(rename_all = "snake_case")]
pub enum RunOutcome {
    Succeeded,
    Failed,
    Skipped,
}

/// One attempt to run a rule for a triggering event.
#[derive(Debug, Clone)]
pub struct AutomationRun {
    pub id: Uuid,
    pub automation_id: Uuid,
    pub task_id: Uuid,
    pub source_activity_id: Option<Uuid>,
    pub chain_depth: i32,
    pub outcome: RunOutcome,
    /// Failure message, or the reason a run was skipped.
    pub error: Option<String>,
    pub started_at: OffsetDateTime,
    pub finished_at: OffsetDateTime,
}

/// Values needed to insert a run row.
#[derive(Debug, Clone)]
pub struct NewRun {
    pub automation_id: Uuid,
    pub task_id: Uuid,
    pub source_activity_id: Option<Uuid>,
    pub idempotency_key: String,
    pub chain_depth: i32,
    pub outcome: RunOutcome,
    pub error: Option<String>,
}
