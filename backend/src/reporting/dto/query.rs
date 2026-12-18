//! Query parameters of the reporting endpoints.

use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::{
    error::AppResult,
    pagination::SortedPageRequest,
    tasks::{
        model::TaskKind,
        order::{TaskOrder, TaskSort},
    },
    validation::Validator,
};

use super::super::{
    model::{BoardFilters, DateBucketKind, DateRange, TaskFilters},
    values::parse_range,
};

/// Extra filters shared by the group and workspace overviews and their
/// exports. The scope's own id is always in the path.
#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct OverviewQuery {
    /// Only tasks in this sprint.
    pub sprint_id: Option<Uuid>,
    /// Only tasks in this epic.
    pub epic_id: Option<Uuid>,
    /// Only tasks assigned to this user.
    pub assignee_id: Option<Uuid>,
    /// Only tasks carrying this tag.
    pub tag_id: Option<Uuid>,
    pub kind: Option<TaskKind>,
}

impl OverviewQuery {
    pub fn into_filters(self) -> TaskFilters {
        TaskFilters {
            sprint_id: self.sprint_id,
            epic_id: self.epic_id,
            assignee_id: self.assignee_id,
            tag_id: self.tag_id,
            kind: self.kind,
        }
    }
}

/// Query of the due-date board. `from` and `to` are inclusive dates in the
/// workspace's time zone and may span at most 366 days.
#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct DateBoardQuery {
    #[param(example = "2026-11-01")]
    pub from: String,
    #[param(example = "2026-11-30")]
    pub to: String,
    pub bucket: DateBucketKind,
    pub sprint_id: Option<Uuid>,
    pub epic_id: Option<Uuid>,
    pub assignee_id: Option<Uuid>,
    pub tag_id: Option<Uuid>,
    pub kind: Option<TaskKind>,
    /// Show subtasks as cards too (default: only top-level tasks).
    pub include_subtasks: Option<bool>,
    /// Cards per column, 1 to 100, default 50.
    pub limit: Option<i64>,
    /// `next_cursor` from one column's previous page.
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Copy)]
pub struct DateBoardParts {
    pub range: DateRange,
    pub bucket: DateBucketKind,
    pub filters: BoardFilters,
    pub page: SortedPageRequest,
}

impl DateBoardQuery {
    pub fn into_parts(self) -> AppResult<DateBoardParts> {
        let mut validator = Validator::default();
        let range = validator.check("range", parse_range(&self.from, &self.to));
        let order = TaskOrder::by(TaskSort::Position);
        let page = SortedPageRequest::parse(
            self.limit,
            self.cursor.as_deref(),
            order.tag(),
            &mut validator,
        );
        let (Some(range), Some(page)) = (range, page) else {
            return Err(validator.into_error());
        };
        Ok(DateBoardParts {
            range,
            bucket: self.bucket,
            filters: BoardFilters {
                sprint_id: self.sprint_id,
                epic_id: self.epic_id,
                assignee_id: self.assignee_id,
                tag_id: self.tag_id,
                kind: self.kind,
                include_subtasks: self.include_subtasks.unwrap_or(false),
            },
            page,
        })
    }
}
