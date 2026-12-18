//! Query parameters of the "my time" endpoints.

use serde::Deserialize;
use utoipa::IntoParams;

use crate::{
    error::{AppError, AppResult},
    tasks::tracking::values::{self, DayRange},
};

/// The date range of a "my time" request, both days included.
#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct DateRangeQuery {
    /// First day, `YYYY-MM-DD`, in the workspace time zone.
    pub from: String,
    /// Last day, `YYYY-MM-DD`. At most a year after `from`.
    pub to: String,
}

/// The date range of a "my time" entries request, with paging.
#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct MyEntriesQuery {
    /// First day, `YYYY-MM-DD`, in the workspace time zone.
    pub from: String,
    /// Last day, `YYYY-MM-DD`. At most a year after `from`.
    pub to: String,
    /// Page size, 1 to 100, default 50.
    pub limit: Option<i64>,
    /// `next_cursor` from the previous page.
    pub cursor: Option<String>,
}

/// Validates a request's date range; `422` names the field at fault.
pub fn day_range(from: &str, to: &str) -> AppResult<DayRange> {
    let from = values::parse_day(from).map_err(|message| AppError::field("from", message))?;
    let to = values::parse_day(to).map_err(|message| AppError::field("to", message))?;
    DayRange::new(from, to).map_err(|message| AppError::field("to", message))
}
