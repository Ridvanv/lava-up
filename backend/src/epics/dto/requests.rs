//! Request bodies and query parameters, parsed into validated commands.

use serde::Deserialize;
use time::Date;
use utoipa::{IntoParams, ToSchema};

use crate::{
    epics::{
        service::{CreateEpic, UpdateEpic},
        values::{EpicColor, EpicDescription, EpicName, check_dates},
    },
    error::AppResult,
    http::extract::present,
    pagination::PageRequest,
    tasks::values::parse_date,
    validation::Validator,
};

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateEpicRequest {
    #[schema(example = "Self-service login")]
    pub name: String,
    /// Markdown, up to 20,000 characters.
    pub description: Option<String>,
    /// `#rrggbb`; `#6366f1` when omitted.
    #[schema(example = "#6366f1")]
    pub color: Option<String>,
    /// `YYYY-MM-DD`.
    #[schema(value_type = Option<String>, format = Date, example = "2026-12-01")]
    pub start_date: Option<String>,
    /// `YYYY-MM-DD`; on or after `start_date`.
    #[schema(value_type = Option<String>, format = Date, example = "2027-02-26")]
    pub target_date: Option<String>,
}

impl CreateEpicRequest {
    pub fn into_command(self) -> AppResult<CreateEpic> {
        let mut validator = Validator::default();
        let name = validator.check("name", EpicName::parse(&self.name));
        let description = self.description.as_deref().map_or(Some(None), |raw| {
            validator.check("description", EpicDescription::parse(raw))
        });
        let color = self
            .color
            .as_deref()
            .map_or(Some(EpicColor::default_color()), |raw| {
                validator.check("color", EpicColor::parse(raw))
            });
        let start_date = date(&mut validator, "start_date", self.start_date.as_deref());
        let target_date = date(&mut validator, "target_date", self.target_date.as_deref());
        let dates = match (start_date, target_date) {
            (Some(start), Some(target)) => validator
                .check("target_date", check_dates(start, target))
                .map(|()| (start, target)),
            // A date that did not parse has recorded its error.
            _ => None,
        };
        let (Some(name), Some(description), Some(color), Some((start_date, target_date))) =
            (name, description, color, dates)
        else {
            return Err(validator.into_error());
        };
        Ok(CreateEpic {
            name,
            description,
            color,
            start_date,
            target_date,
        })
    }
}

/// Only the fields present are changed; `null` clears the description or a date.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateEpicRequest {
    pub name: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<String>)]
    pub description: Option<Option<String>>,
    pub color: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<String>, format = Date)]
    pub start_date: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<String>, format = Date)]
    pub target_date: Option<Option<String>>,
}

impl UpdateEpicRequest {
    pub fn into_command(self) -> AppResult<UpdateEpic> {
        let mut validator = Validator::default();
        let name = self.name.as_deref().map_or(Some(None), |raw| {
            validator.check("name", EpicName::parse(raw)).map(Some)
        });
        let description = match self.description {
            None => Some(None),
            Some(None) => Some(Some(None)),
            Some(Some(raw)) => validator
                .check("description", EpicDescription::parse(&raw))
                .map(Some),
        };
        let color = self.color.as_deref().map_or(Some(None), |raw| {
            validator.check("color", EpicColor::parse(raw)).map(Some)
        });
        let start_date = self.start_date.map_or(Some(None), |raw| {
            date(&mut validator, "start_date", raw.as_deref()).map(Some)
        });
        let target_date = self.target_date.map_or(Some(None), |raw| {
            date(&mut validator, "target_date", raw.as_deref()).map(Some)
        });
        let (Some(name), Some(description), Some(color), Some(start_date), Some(target_date)) =
            (name, description, color, start_date, target_date)
        else {
            return Err(validator.into_error());
        };
        Ok(UpdateEpic {
            name,
            description,
            color,
            start_date,
            target_date,
        })
    }
}

#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct ListEpicsQuery {
    /// List the archived epics instead of the active ones.
    pub archived: Option<bool>,
    /// Page size, 1 to 100, default 50.
    pub limit: Option<i64>,
    /// `next_cursor` from the previous page.
    pub cursor: Option<String>,
}

impl ListEpicsQuery {
    pub fn into_parts(self) -> AppResult<(bool, PageRequest)> {
        let mut validator = Validator::default();
        let page = PageRequest::parse(self.limit, self.cursor.as_deref(), &mut validator)
            .ok_or_else(|| validator.into_error())?;
        Ok((self.archived.unwrap_or(false), page))
    }
}

/// `Some(None)` for a missing date, `None` (error recorded) for an invalid one.
fn date(validator: &mut Validator, field: &'static str, raw: Option<&str>) -> Option<Option<Date>> {
    raw.map_or(Some(None), |raw| {
        validator.check(field, parse_date(raw)).map(Some)
    })
}
