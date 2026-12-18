//! Domain types for saved dashboards. Configurations are typed in `config`;
//! this module only holds persisted rows and the grid value object.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use super::config::WidgetConfig;

/// Who may read a saved dashboard. Owners and admins may always edit it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[sqlx(
    type_name = "dashboards.dashboard_visibility",
    rename_all = "snake_case"
)]
#[serde(rename_all = "snake_case")]
pub enum DashboardVisibility {
    Private,
    Workspace,
    Group,
}

/// The fixed set of widgets a dashboard can hold. One `WidgetConfig` variant
/// belongs to each kind, so stored JSON can never name an unknown widget.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[sqlx(
    type_name = "dashboards.dashboard_widget_kind",
    rename_all = "snake_case"
)]
#[serde(rename_all = "snake_case")]
pub enum WidgetKind {
    StatusBreakdown,
    Workload,
    SprintBurndown,
    TimeTracked,
    CustomFieldSummary,
    TaskList,
    Note,
}

impl WidgetKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::StatusBreakdown => "status_breakdown",
            Self::Workload => "workload",
            Self::SprintBurndown => "sprint_burndown",
            Self::TimeTracked => "time_tracked",
            Self::CustomFieldSummary => "custom_field_summary",
            Self::TaskList => "task_list",
            Self::Note => "note",
        }
    }
}

/// A user-built saved dashboard. `group_id` is set exactly for group dashboards.
#[derive(Debug, Clone)]
pub struct Dashboard {
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub group_id: Option<Uuid>,
    pub owner_id: Uuid,
    pub visibility: DashboardVisibility,
    pub name: String,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
    pub archived_at: Option<OffsetDateTime>,
}

impl Dashboard {
    pub fn is_owner(&self, user_id: Uuid) -> bool {
        self.owner_id == user_id
    }
}

/// Position on the 12-column grid. The database repeats these bounds so a
/// direct write cannot place a widget outside the grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct WidgetLayout {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// A saved widget. `configuration` is the serialized typed enum, never raw
/// client JSON.
#[derive(Debug, Clone)]
pub struct Widget {
    pub id: Uuid,
    pub dashboard_id: Uuid,
    pub kind: WidgetKind,
    pub title: String,
    pub layout: sqlx::types::Json<WidgetLayout>,
    pub configuration: sqlx::types::Json<WidgetConfig>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

/// One row of an atomic layout update.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct LayoutItem {
    pub id: Uuid,
    #[serde(flatten)]
    pub layout: WidgetLayout,
}
