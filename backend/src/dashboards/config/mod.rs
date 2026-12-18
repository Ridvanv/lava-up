//! Typed widget configurations. Every JSON value written to
//! `dashboard_widgets.configuration` is produced by serializing one of these
//! variants; clients never write the stored object directly.

mod filters;
mod parse;

pub use filters::{SavedParentFilter, SavedSprintFilter, SavedTaskFilter, SavedTaskSort};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::dashboards::model::WidgetKind;

/// Which tasks a widget summarizes. Must resolve to the dashboard workspace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ScopeConfig {
    Group { id: Uuid },
    Workspace { id: Uuid },
    Sprint { id: Uuid },
    Epic { id: Uuid },
}

/// The shared narrowing used by the reporting overview queries.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MetricFilters {
    pub sprint_id: Option<Uuid>,
    pub epic_id: Option<Uuid>,
    pub assignee_id: Option<Uuid>,
    pub tag_id: Option<Uuid>,
    #[serde(default)]
    pub kind: Option<crate::tasks::model::TaskKind>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatusGrouping {
    Category,
    Status,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TimeGrouping {
    User,
    Epic,
}

/// One variant per widget kind; the `kind` tag is stored with the variant so a
/// row can be decoded without trusting its separate `kind` column.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WidgetConfig {
    StatusBreakdown {
        scope: ScopeConfig,
        #[serde(default)]
        filters: MetricFilters,
        group_by: StatusGrouping,
    },
    Workload {
        scope: ScopeConfig,
        #[serde(default)]
        filters: MetricFilters,
    },
    SprintBurndown {
        sprint_id: Uuid,
    },
    TimeTracked {
        scope: ScopeConfig,
        #[serde(default)]
        filters: MetricFilters,
        group_by: TimeGrouping,
    },
    CustomFieldSummary {
        scope: ScopeConfig,
        #[serde(default)]
        filters: MetricFilters,
        field_id: Uuid,
    },
    TaskList {
        group_id: Uuid,
        #[serde(default)]
        filter: SavedTaskFilter,
        sort: SavedTaskSort,
        #[serde(default = "default_task_limit")]
        limit: i64,
    },
    Note {
        markdown: String,
    },
}

fn default_task_limit() -> i64 {
    20
}

impl WidgetConfig {
    pub fn kind(&self) -> WidgetKind {
        match self {
            Self::StatusBreakdown { .. } => WidgetKind::StatusBreakdown,
            Self::Workload { .. } => WidgetKind::Workload,
            Self::SprintBurndown { .. } => WidgetKind::SprintBurndown,
            Self::TimeTracked { .. } => WidgetKind::TimeTracked,
            Self::CustomFieldSummary { .. } => WidgetKind::CustomFieldSummary,
            Self::TaskList { .. } => WidgetKind::TaskList,
            Self::Note { .. } => WidgetKind::Note,
        }
    }
}

pub use parse::parse_config;
