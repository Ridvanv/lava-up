//! Actions run in the order the rule lists them.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    error::AppError,
    tasks::{
        checklists::values::ChecklistName,
        comments::values::CommentBody,
        model::{PlainFieldValue, TaskPriority},
        values::TaskTitle,
    },
};

/// The date a relative due date is counted from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum DueDateBase {
    Today,
    StartDate,
}

/// One change an automation makes through the normal task services.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Action {
    SetStatus {
        status_id: Uuid,
    },
    SetPriority {
        priority: TaskPriority,
    },
    AddAssignee {
        user_id: Uuid,
    },
    RemoveAssignee {
        user_id: Uuid,
    },
    AddTag {
        tag_id: Uuid,
    },
    RemoveTag {
        tag_id: Uuid,
    },
    SetField {
        field_id: Uuid,
        value: PlainFieldValue,
    },
    SetRelativeDueDate {
        days: i32,
        base: DueDateBase,
    },
    MoveToSprint {
        sprint_id: Uuid,
    },
    MoveToBacklog,
    CreateSubtask {
        title: String,
    },
    AddChecklist {
        name: String,
    },
    PostComment {
        body: String,
    },
    Notify {
        #[serde(default)]
        users: Vec<Uuid>,
        #[serde(default)]
        watchers: bool,
    },
}

impl Action {
    /// Validates values that do not need the database. References are checked
    /// by `config::validate_references` when the rule is saved.
    pub fn validate(&self) -> Result<(), AppError> {
        match self {
            Self::SetRelativeDueDate { days, .. } if !(-365..=365).contains(days) => Err(
                AppError::field("actions", "relative due date must be within a year"),
            ),
            Self::CreateSubtask { title } => TaskTitle::parse(title)
                .map(|_| ())
                .map_err(|message| AppError::field("actions", message)),
            Self::AddChecklist { name } => ChecklistName::parse(name)
                .map(|_| ())
                .map_err(|message| AppError::field("actions", message)),
            Self::PostComment { body } => CommentBody::parse(body)
                .map(|_| ())
                .map_err(|message| AppError::field("actions", message)),
            Self::Notify { users, watchers } if users.is_empty() && !watchers => {
                Err(AppError::field("actions", "notify needs users or watchers"))
            }
            Self::Notify { users, .. } if users.len() > 20 => {
                Err(AppError::field("actions", "notify at most 20 users"))
            }
            Self::SetField {
                value: PlainFieldValue::Labels(ids),
                ..
            } if ids.is_empty() => Err(AppError::field("actions", "labels must not be empty")),
            _ => Ok(()),
        }
    }
}
