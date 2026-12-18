//! Every trigger the worker understands. `kind` is the stable stored tag.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{error::AppError, statuses::model::StatusCategory};

/// A status or a category, used by the status-changed trigger.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum StatusSelector {
    Status { status_id: Uuid },
    Category { category: StatusCategory },
}

/// What starts a rule. `None` on `from`/`to` means "any".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Trigger {
    TaskCreated,
    StatusChanged {
        #[serde(default)]
        from: Option<StatusSelector>,
        #[serde(default)]
        to: Option<StatusSelector>,
    },
    AssigneeAdded,
    PriorityChanged,
    TagAdded,
    CustomFieldChanged {
        /// `null` means any field of the group.
        #[serde(default)]
        field_id: Option<Uuid>,
    },
    ChecklistCompleted,
    DueDateReached {
        /// Negative: days before the due date; positive: days after.
        #[serde(default)]
        offset_days: i32,
    },
}

impl Trigger {
    /// Checks syntax and bounded numbers. Group references are checked by the
    /// service when a rule is saved.
    pub fn validate(&self) -> Result<(), AppError> {
        match self {
            Self::DueDateReached { offset_days } if !(-365..=365).contains(offset_days) => Err(
                AppError::field("trigger", "offset_days must be between -365 and 365"),
            ),
            _ => Ok(()),
        }
    }
}
