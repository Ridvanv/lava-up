//! Request bodies and query parameters, parsed into validated commands.

use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::{
    error::AppResult,
    http::extract::present,
    pagination::PageRequest,
    sprints::{
        model::SprintStatus,
        service::{CreateSprint, UpdateSprint},
        values::{SprintDates, SprintGoal, SprintName},
    },
    tasks::values::parse_date,
    validation::Validator,
};

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateSprintRequest {
    #[schema(example = "Sprint 12")]
    pub name: String,
    /// The sprint goal; Markdown, up to 2,000 characters.
    pub goal: Option<String>,
    /// `YYYY-MM-DD`.
    #[schema(value_type = String, format = Date, example = "2026-11-23")]
    pub start_date: String,
    /// `YYYY-MM-DD`; on or after `start_date`.
    #[schema(value_type = String, format = Date, example = "2026-12-04")]
    pub end_date: String,
    /// An active member of the group.
    pub lead_id: Uuid,
}

impl CreateSprintRequest {
    pub fn into_command(self) -> AppResult<CreateSprint> {
        let mut validator = Validator::default();
        let name = validator.check("name", SprintName::parse(&self.name));
        let goal = self.goal.as_deref().map_or(Some(None), |raw| {
            validator.check("goal", SprintGoal::parse(raw))
        });
        let start = validator.check("start_date", parse_date(&self.start_date));
        let end = validator.check("end_date", parse_date(&self.end_date));
        let dates = match (start, end) {
            (Some(start), Some(end)) => validator.check("end_date", SprintDates::new(start, end)),
            _ => None,
        };
        let (Some(name), Some(goal), Some(dates)) = (name, goal, dates) else {
            return Err(validator.into_error());
        };
        Ok(CreateSprint {
            name,
            goal,
            dates,
            lead_id: self.lead_id,
        })
    }
}

/// Only the fields present are changed. `"goal": null` clears the goal; the
/// dates and the lead can be changed but not cleared.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateSprintRequest {
    pub name: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<String>)]
    pub goal: Option<Option<String>>,
    /// `YYYY-MM-DD`.
    #[schema(value_type = Option<String>, format = Date)]
    pub start_date: Option<String>,
    /// `YYYY-MM-DD`; on or after the (new) start date.
    #[schema(value_type = Option<String>, format = Date)]
    pub end_date: Option<String>,
    /// An active member of the group.
    pub lead_id: Option<Uuid>,
}

impl UpdateSprintRequest {
    pub fn into_command(self) -> AppResult<UpdateSprint> {
        let mut validator = Validator::default();
        let name = self.name.as_deref().map_or(Some(None), |raw| {
            validator.check("name", SprintName::parse(raw)).map(Some)
        });
        let goal = match self.goal {
            None => Some(None),
            Some(None) => Some(Some(None)),
            Some(Some(raw)) => validator.check("goal", SprintGoal::parse(&raw)).map(Some),
        };
        let start_date = self.start_date.as_deref().map_or(Some(None), |raw| {
            validator.check("start_date", parse_date(raw)).map(Some)
        });
        let end_date = self.end_date.as_deref().map_or(Some(None), |raw| {
            validator.check("end_date", parse_date(raw)).map(Some)
        });
        let (Some(name), Some(goal), Some(start_date), Some(end_date)) =
            (name, goal, start_date, end_date)
        else {
            return Err(validator.into_error());
        };
        Ok(UpdateSprint {
            name,
            goal,
            start_date,
            end_date,
            lead_id: self.lead_id,
        })
    }
}

/// Who the sprint's story points are hidden from. Replaces the current list.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct LockSprintPointsRequest {
    /// User ids, at least one besides the caller (the caller is left out),
    /// at most 500.
    pub hidden_from: Vec<Uuid>,
}

/// Where the sprint's unfinished tasks go.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CompleteSprintRequest {
    /// A planned or active sprint of the same group; `null` or omitted moves
    /// them to the backlog.
    pub move_to_sprint_id: Option<Uuid>,
}

#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct ListSprintsQuery {
    /// Only sprints with this status.
    pub status: Option<SprintStatus>,
    /// Page size, 1 to 100, default 50.
    pub limit: Option<i64>,
    /// `next_cursor` from the previous page.
    pub cursor: Option<String>,
}

impl ListSprintsQuery {
    pub fn into_parts(self) -> AppResult<(Option<SprintStatus>, PageRequest)> {
        let mut validator = Validator::default();
        let page = PageRequest::parse(self.limit, self.cursor.as_deref(), &mut validator)
            .ok_or_else(|| validator.into_error())?;
        Ok((self.status, page))
    }
}
