//! Typed rule configuration. Every stored rule is parsed into these enums at
//! the API edge and written back from them, so `jsonb` can never hold a rule
//! the worker cannot read.

mod action;
mod condition;
mod parse;
mod refs;
mod trigger;

pub use action::{Action, DueDateBase};
pub use condition::{Condition, FieldComparison};
pub use parse::{parse_config, validate_references};
pub use trigger::{StatusSelector, Trigger};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{AppError, AppResult};

/// The complete rule behind one automation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AutomationConfig {
    pub trigger: Trigger,
    /// All conditions must hold.
    pub conditions: Vec<Condition>,
    /// Actions run in this order.
    pub actions: Vec<Action>,
}

impl AutomationConfig {
    /// Serializes only from the typed value (never from a client object).
    pub fn to_json(&self) -> AppResult<(Value, Value, Value)> {
        Ok((
            serde_json::to_value(&self.trigger)
                .map_err(|error| AppError::Internal(error.into()))?,
            serde_json::to_value(&self.conditions)
                .map_err(|error| AppError::Internal(error.into()))?,
            serde_json::to_value(&self.actions)
                .map_err(|error| AppError::Internal(error.into()))?,
        ))
    }

    /// Checks limits that need no database access. References are checked by
    /// [`validate_references`] in the service.
    pub fn validate(&self) -> AppResult<()> {
        if self.conditions.len() > 20 {
            return Err(AppError::field(
                "conditions",
                "may contain at most 20 conditions",
            ));
        }
        if self.actions.is_empty() || self.actions.len() > 20 {
            return Err(AppError::field(
                "actions",
                "must contain between 1 and 20 actions",
            ));
        }
        for condition in &self.conditions {
            condition.validate()?;
        }
        for action in &self.actions {
            action.validate()?;
        }
        self.trigger.validate()
    }
}
