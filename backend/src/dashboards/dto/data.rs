//! Widget payloads. All data is derived on the read; none of these values is
//! stored in the dashboard row.

use serde::Serialize;
use time::Date;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    dashboards::model::WidgetKind,
    progress::ProgressResponse,
    reporting::dto::{DropdownOptionCountResponse, NumberFieldSummaryResponse, UserTimeResponse},
    statuses::model::StatusCategory,
    tasks::dto::TaskResponse,
    validation::day_text,
};

#[derive(Serialize, ToSchema)]
pub struct DashboardDataResponse {
    pub dashboard_id: Uuid,
    pub widgets: Vec<WidgetDataResponse>,
}

#[derive(Serialize, ToSchema)]
pub struct WidgetDataResponse {
    pub widget_id: Uuid,
    pub kind: WidgetKind,
    pub title: String,
    pub data: WidgetData,
}

#[derive(Serialize, ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WidgetData {
    StatusBreakdown(StatusBreakdownData),
    Workload(WorkloadData),
    SprintBurndown(SprintBurndownData),
    TimeTracked(TimeTrackedData),
    CustomFieldSummary(CustomFieldSummaryData),
    TaskList(TaskListData),
    Note(NoteData),
}

#[derive(Serialize, ToSchema)]
pub struct StatusCountResponse {
    pub status_id: Uuid,
    pub name: String,
    pub category: StatusCategory,
    pub task_count: i64,
    /// Story points, with unestimated tasks adding none.
    pub points: i64,
}

#[derive(Serialize, ToSchema)]
#[serde(tag = "group_by", rename_all = "snake_case")]
pub enum StatusBreakdownData {
    Category { progress: ProgressResponse },
    Status { rows: Vec<StatusCountResponse> },
}

#[derive(Serialize, ToSchema)]
pub struct WorkloadRow {
    /// `null` is the unassigned row.
    pub user_id: Option<Uuid>,
    pub display_name: String,
    /// Not-started and active tasks, subtasks included.
    pub open_tasks: i64,
    pub open_points: i64,
}

#[derive(Serialize, ToSchema)]
pub struct WorkloadData {
    pub rows: Vec<WorkloadRow>,
}

#[derive(Serialize, ToSchema)]
pub struct BurndownPoint {
    #[serde(with = "day_text")]
    #[schema(value_type = String, example = "2026-11-27")]
    pub date: Date,
    pub remaining_tasks: i64,
    pub remaining_points: i64,
    pub completed_tasks: i64,
    pub completed_points: i64,
}

#[derive(Serialize, ToSchema)]
pub struct SprintBurndownData {
    pub sprint_id: Uuid,
    pub name: String,
    pub total_tasks: i64,
    pub total_points: i64,
    pub series: Vec<BurndownPoint>,
}

#[derive(Serialize, ToSchema)]
pub struct EpicTimeResponse {
    pub epic_id: Option<Uuid>,
    pub name: String,
    pub seconds: i64,
}

#[derive(Serialize, ToSchema)]
#[serde(tag = "group_by", rename_all = "snake_case")]
pub enum TimeTrackedData {
    User {
        estimate_minutes: i64,
        spent_seconds: i64,
        by_user: Vec<UserTimeResponse>,
    },
    Epic {
        estimate_minutes: i64,
        spent_seconds: i64,
        by_epic: Vec<EpicTimeResponse>,
    },
}

#[derive(Serialize, ToSchema)]
pub struct CustomFieldSummaryData {
    pub field_id: Uuid,
    pub numbers: Vec<NumberFieldSummaryResponse>,
    pub dropdowns: Vec<DropdownOptionCountResponse>,
}

#[derive(Serialize, ToSchema)]
pub struct TaskListData {
    /// At most the saved limit of tasks, in the saved order.
    pub tasks: Vec<TaskResponse>,
}

#[derive(Serialize, ToSchema)]
pub struct NoteData {
    pub markdown: String,
}

macro_rules! into_widget_data {
    ($($variant:ident($type:ty)),+ $(,)?) => {
        $(
            impl From<$type> for WidgetData {
                fn from(value: $type) -> Self {
                    Self::$variant(value)
                }
            }
        )+
    };
}

into_widget_data!(
    StatusBreakdown(StatusBreakdownData),
    Workload(WorkloadData),
    SprintBurndown(SprintBurndownData),
    TimeTracked(TimeTrackedData),
    CustomFieldSummary(CustomFieldSummaryData),
    TaskList(TaskListData),
    Note(NoteData),
);
