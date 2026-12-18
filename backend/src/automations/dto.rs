//! REST shapes. Requests deserialize straight into typed rule enums; responses
//! expose the same enums so clients never have to interpret loose JSON.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{http::extract::present, pagination::Paginated};

use super::{
    config::{Action, Condition, Trigger},
    model::{Automation, AutomationRun, RunOutcome},
};

fn enabled_by_default() -> bool {
    true
}

/// One rule a manager wants to create.
#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateAutomationRequest {
    pub name: String,
    #[serde(default = "enabled_by_default")]
    pub enabled: bool,
    pub trigger: Trigger,
    #[serde(default)]
    pub conditions: Vec<Condition>,
    pub actions: Vec<Action>,
}

/// Missing fields leave the stored rule unchanged; explicit `null` clears the
/// optional name.
#[derive(Debug, Deserialize, ToSchema)]
pub struct PatchAutomationRequest {
    #[serde(default, deserialize_with = "present")]
    pub name: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    pub enabled: Option<Option<bool>>,
    #[serde(default, deserialize_with = "present")]
    pub trigger: Option<Option<Trigger>>,
    #[serde(default, deserialize_with = "present")]
    pub conditions: Option<Option<Vec<Condition>>>,
    #[serde(default, deserialize_with = "present")]
    pub actions: Option<Option<Vec<Action>>>,
}

/// A stored rule as returned by REST.
#[derive(Debug, Serialize, ToSchema)]
pub struct AutomationResponse {
    pub id: Uuid,
    pub group_id: Uuid,
    pub name: String,
    pub enabled: bool,
    pub trigger: Trigger,
    pub conditions: Vec<Condition>,
    pub actions: Vec<Action>,
    pub created_by: Option<Uuid>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

impl From<Automation> for AutomationResponse {
    fn from(rule: Automation) -> Self {
        let (trigger, conditions, actions) = rule.config();
        Self {
            id: rule.id,
            group_id: rule.group_id,
            name: rule.name,
            enabled: rule.enabled,
            trigger,
            conditions,
            actions,
            created_by: rule.created_by,
            created_at: rule.created_at,
            updated_at: rule.updated_at,
        }
    }
}

/// One recorded attempt.
#[derive(Debug, Serialize, ToSchema)]
pub struct AutomationRunResponse {
    pub id: Uuid,
    pub automation_id: Uuid,
    pub task_id: Uuid,
    pub source_activity_id: Option<Uuid>,
    pub chain_depth: i32,
    pub outcome: RunOutcome,
    pub error: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub started_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub finished_at: OffsetDateTime,
}

impl From<AutomationRun> for AutomationRunResponse {
    fn from(run: AutomationRun) -> Self {
        Self {
            id: run.id,
            automation_id: run.automation_id,
            task_id: run.task_id,
            source_activity_id: run.source_activity_id,
            chain_depth: run.chain_depth,
            outcome: run.outcome,
            error: run.error,
            started_at: run.started_at,
            finished_at: run.finished_at,
        }
    }
}

/// Enables or disables a rule without rewriting it.
#[derive(Debug, Deserialize, ToSchema)]
pub struct SetEnabledRequest {
    pub enabled: bool,
}

/// The task a dry run reports on.
#[derive(Debug, Deserialize, ToSchema)]
pub struct DryRunRequest {
    pub task_id: Uuid,
}

/// One condition and whether it holds for the supplied task.
#[derive(Debug, Serialize, ToSchema)]
pub struct ConditionResult {
    pub condition: Condition,
    pub passed: bool,
}

/// What the rule would do for the supplied task; no change is made by this
/// endpoint. `would_run` also accounts for enabled state, archived targets and
/// the rule's per-task rate limit; a trigger still needs a real activity.
#[derive(Debug, Serialize, ToSchema)]
pub struct DryRunResponse {
    pub would_run: bool,
    pub conditions: Vec<ConditionResult>,
    pub actions: Vec<Action>,
}

/// A page of runs, newest first.
pub type RunPage = Paginated<AutomationRunResponse>;
