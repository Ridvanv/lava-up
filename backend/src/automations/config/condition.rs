//! Conditions are combined with AND on a single task.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    error::AppError,
    tasks::model::{PlainFieldValue, TaskPriority},
};

/// How a custom field is compared. Equality works for every kind; order
/// comparisons are valid for numbers and dates (checked when saving).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum FieldComparison {
    Equals,
    GreaterThan,
    LessThan,
}

/// One condition on the task that triggered the rule.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Condition {
    StatusIn {
        #[serde(default)]
        statuses: Vec<Uuid>,
        #[serde(default)]
        categories: Vec<crate::statuses::model::StatusCategory>,
    },
    PriorityIn {
        priorities: Vec<TaskPriority>,
    },
    HasTag {
        tag_id: Uuid,
    },
    AssigneeIncludes {
        user_id: Uuid,
    },
    Field {
        field_id: Uuid,
        comparison: FieldComparison,
        value: PlainFieldValue,
    },
    Subtask {
        is_subtask: bool,
    },
    /// In any sprint (or none), or with `sprint_id`, in that one sprint of the
    /// group: one rule per sprint, e.g. a different reviewer each sprint.
    Sprint {
        in_sprint: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sprint_id: Option<Uuid>,
    },
    /// Only these tasks (tickets), e.g. a "Review message" that tags a
    /// different reviewer for each ticket of a sprint.
    TaskIn {
        task_ids: Vec<Uuid>,
    },
    /// Run at most once per task: skipped once the rule has succeeded on it.
    /// Checked by the engine against the run history, not on the task.
    OncePerTask,
}

impl Condition {
    pub fn validate(&self) -> Result<(), AppError> {
        let (field, empty) = match self {
            Self::StatusIn {
                statuses,
                categories,
            } => ("statuses", statuses.is_empty() && categories.is_empty()),
            Self::PriorityIn { priorities } => ("priorities", priorities.is_empty()),
            Self::TaskIn { task_ids } if task_ids.len() > 100 => {
                return Err(AppError::field("conditions", "at most 100 tasks"));
            }
            Self::TaskIn { task_ids } => ("task_ids", task_ids.is_empty()),
            Self::Field { value, .. } => (
                "value",
                match value {
                    PlainFieldValue::Labels(ids) => ids.is_empty(),
                    PlainFieldValue::Text(text) => text.trim().is_empty(),
                    _ => false,
                },
            ),
            Self::Sprint {
                in_sprint: false,
                sprint_id: Some(_),
            } => {
                return Err(AppError::field(
                    "conditions",
                    "a sprint condition with sprint_id needs in_sprint true",
                ));
            }
            _ => return Ok(()),
        };
        if empty {
            return Err(AppError::field(field, "must not be empty"));
        }
        Ok(())
    }
}
