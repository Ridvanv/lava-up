//! The serializable subset of task-list filters used by a saved widget.
//! Dates are validated as they are deserialized, so an invalid filter cannot be
//! stored even before id checks run in the service.

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use time::Date;
use uuid::Uuid;

use crate::tasks::{
    filter::TaskFilter,
    model::{TaskKind, TaskPriority},
    values::parse_date,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SavedTaskFilter {
    pub status_id: Option<Uuid>,
    pub assignee_id: Option<Uuid>,
    #[serde(default)]
    pub kind: Option<TaskKind>,
    pub priority: Option<TaskPriority>,
    pub tag_id: Option<Uuid>,
    #[serde(with = "optional_date")]
    pub start_from: Option<Date>,
    #[serde(with = "optional_date")]
    pub start_to: Option<Date>,
    #[serde(with = "optional_date")]
    pub due_from: Option<Date>,
    #[serde(with = "optional_date")]
    pub due_to: Option<Date>,
    #[serde(with = "optional_date")]
    pub window_from: Option<Date>,
    #[serde(with = "optional_date")]
    pub window_to: Option<Date>,
    pub parent: SavedParentFilter,
    pub sprint: SavedSprintFilter,
    pub epic_id: Option<Uuid>,
    pub search: Option<String>,
    pub archived: bool,
    pub field_id: Option<Uuid>,
    pub field_value: Option<String>,
}

impl Default for SavedTaskFilter {
    fn default() -> Self {
        Self {
            status_id: None,
            assignee_id: None,
            kind: None,
            priority: None,
            tag_id: None,
            start_from: None,
            start_to: None,
            due_from: None,
            due_to: None,
            window_from: None,
            window_to: None,
            parent: SavedParentFilter::Any,
            sprint: SavedSprintFilter::Any,
            epic_id: None,
            search: None,
            archived: false,
            field_id: None,
            field_value: None,
        }
    }
}

impl SavedTaskFilter {
    /// Converts the saved, already parsed values into the task service's
    /// filter. The service still validates ids and search text.
    pub fn into_filter(self) -> TaskFilter {
        TaskFilter {
            status_id: self.status_id,
            assignee_id: self.assignee_id,
            kind: self.kind,
            priority: self.priority,
            tag_id: self.tag_id,
            start: crate::tasks::filter::DateRange {
                from: self.start_from,
                to: self.start_to,
            },
            due: crate::tasks::filter::DateRange {
                from: self.due_from,
                to: self.due_to,
            },
            window: match (self.window_from, self.window_to) {
                (Some(from), Some(to)) => Some(crate::tasks::filter::DateWindow { from, to }),
                _ => None,
            },
            parent: match self.parent {
                SavedParentFilter::Any => crate::tasks::filter::ParentFilter::Any,
                SavedParentFilter::TopLevel => crate::tasks::filter::ParentFilter::TopLevel,
                SavedParentFilter::Of { id } => crate::tasks::filter::ParentFilter::Of(id),
                SavedParentFilter::DescendantsOf { id } => {
                    crate::tasks::filter::ParentFilter::DescendantsOf(id)
                }
            },
            sprint: match self.sprint {
                SavedSprintFilter::Any => crate::tasks::filter::SprintFilter::Any,
                SavedSprintFilter::Backlog => crate::tasks::filter::SprintFilter::Backlog,
                SavedSprintFilter::Of { id } => crate::tasks::filter::SprintFilter::Of(id),
            },
            epic_id: self.epic_id,
            search: None,
            archived: self.archived,
            field: None,
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SavedParentFilter {
    #[default]
    Any,
    TopLevel,
    Of {
        id: Uuid,
    },
    DescendantsOf {
        id: Uuid,
    },
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SavedSprintFilter {
    #[default]
    Any,
    Backlog,
    Of {
        id: Uuid,
    },
}

/// The chosen sort of a saved task list. Field sorts name an active field of
/// the list's group; the task service checks that when data is computed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SavedTaskSort {
    Position,
    DueDate,
    StartDate,
    Priority,
    Created,
    Field { field_id: Uuid },
}

mod optional_date {
    use super::*;

    pub fn serialize<S: Serializer>(date: &Option<Date>, serializer: S) -> Result<S::Ok, S::Error> {
        match date {
            Some(date) => serializer.serialize_str(&crate::tasks::values::format_date(*date)),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<Date>, D::Error> {
        let raw = Option::<String>::deserialize(deserializer)?;
        raw.map(|value| parse_date(&value).map_err(serde::de::Error::custom))
            .transpose()
    }
}
