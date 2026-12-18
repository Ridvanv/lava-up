//! A custom field value, parsed by the field's kind.
//!
//! Every value written to the database goes through [`FieldValue`], which
//! also derives the two keys stored with it: the **sort key** (an `i64` whose
//! order is the value's order, for keyset sorting) and the **match key** (a
//! canonical text for equality filters). Computing both here, once, keeps
//! sorting, cursors and filters in agreement.

mod filter;

pub use filter::{FieldFilterValue, parse_filter};

use serde_json::Value;
use time::Date;
use uuid::Uuid;

use crate::tasks::fields::model::FieldKind;
use crate::{
    tasks::values::{format_date, parse_date},
    users::values::Email,
    validation::optional_multi_line_text,
};

const MAX_TEXT_CHARS: usize = 5_000;
const MAX_URL_CHARS: usize = 2_048;
/// Most options one labels value can hold.
pub const MAX_LABELS_PER_VALUE: usize = 20;

/// A valid value for a field of a given kind.
#[derive(Debug, Clone, PartialEq)]
pub enum FieldValue {
    Text(String),
    Number(f64),
    Date(Date),
    Checkbox(bool),
    Url(String),
    Email(String),
    /// An option of the field.
    Dropdown(Uuid),
    /// Options of the field, distinct, in the order given.
    Labels(Vec<Uuid>),
    /// A member of the task's group.
    User(Uuid),
}

impl FieldValue {
    /// Parses a JSON value for a field of `kind`.
    pub fn parse(kind: FieldKind, raw: &Value) -> Result<Self, String> {
        match kind {
            FieldKind::Text => {
                let text = raw.as_str().ok_or("must be a string")?;
                optional_multi_line_text(text, MAX_TEXT_CHARS)?
                    .map(Self::Text)
                    .ok_or_else(|| "must not be blank (clear the value instead)".to_owned())
            }
            FieldKind::Number => raw
                .as_f64()
                .filter(|number| number.is_finite())
                .map(|number| Self::Number(if number == 0.0 { 0.0 } else { number }))
                .ok_or_else(|| "must be a finite number".to_owned()),
            FieldKind::Date => {
                parse_date(raw.as_str().ok_or("must be a date string")?).map(Self::Date)
            }
            FieldKind::Checkbox => raw
                .as_bool()
                .map(Self::Checkbox)
                .ok_or_else(|| "must be true or false".to_owned()),
            FieldKind::Url => parse_url(raw.as_str().ok_or("must be a string")?).map(Self::Url),
            FieldKind::Email => Email::parse(raw.as_str().ok_or("must be a string")?)
                .map(|email| Self::Email(email.as_str().to_owned())),
            FieldKind::Dropdown => parse_uuid(raw).map(Self::Dropdown),
            FieldKind::User => parse_uuid(raw).map(Self::User),
            FieldKind::Labels => parse_labels(raw).map(Self::Labels),
        }
    }

    /// Order-preserving key for sorting, for the sortable kinds (see
    /// [`FieldKind::is_sortable`]). Dropdown values sort by the option's
    /// position, which the caller supplies.
    pub fn sort_key(&self, option_position: Option<i32>) -> Option<i64> {
        match self {
            Self::Number(number) => Some(number_sort_key(*number)),
            Self::Date(date) => Some(i64::from(date.to_julian_day())),
            Self::Checkbox(checked) => Some(i64::from(*checked)),
            Self::Dropdown(_) => option_position.map(i64::from),
            Self::Text(_) | Self::Url(_) | Self::Email(_) | Self::Labels(_) | Self::User(_) => None,
        }
    }

    /// The value as the API shows it (dates as `YYYY-MM-DD`, ids as strings).
    pub fn to_json(&self) -> Value {
        match self {
            Self::Text(text) | Self::Url(text) | Self::Email(text) => Value::from(text.as_str()),
            Self::Number(number) => Value::from(*number),
            Self::Date(date) => Value::from(format_date(*date)),
            Self::Checkbox(checked) => Value::from(*checked),
            Self::Dropdown(id) | Self::User(id) => Value::from(id.to_string()),
            Self::Labels(ids) => Value::from(ids.iter().map(Uuid::to_string).collect::<Vec<_>>()),
        }
    }

    /// Canonical text compared by equality filters. Labels match per option
    /// instead (see the labels table), so they have none.
    pub fn match_key(&self) -> Option<String> {
        match self {
            Self::Text(text) | Self::Url(text) | Self::Email(text) => Some(text.to_lowercase()),
            Self::Number(number) => Some(number.to_string()),
            Self::Date(date) => Some(format_date(*date)),
            Self::Checkbox(checked) => Some(checked.to_string()),
            Self::Dropdown(id) | Self::User(id) => Some(id.to_string()),
            Self::Labels(_) => None,
        }
    }
}

/// Maps a finite `f64` to an `i64` with the same order (negative numbers
/// reversed bitwise), so numbers sort correctly as integers.
fn number_sort_key(number: f64) -> i64 {
    let bits = i64::from_ne_bytes(number.to_bits().to_ne_bytes());
    if bits < 0 { bits ^ i64::MAX } else { bits }
}

fn parse_uuid(raw: &Value) -> Result<Uuid, String> {
    raw.as_str()
        .and_then(|text| Uuid::parse_str(text).ok())
        .ok_or_else(|| "must be an id".to_owned())
}

fn parse_labels(raw: &Value) -> Result<Vec<Uuid>, String> {
    let entries = raw.as_array().ok_or("must be a list of option ids")?;
    let mut labels: Vec<Uuid> = Vec::with_capacity(entries.len());
    for entry in entries {
        let id = parse_uuid(entry)?;
        if labels.contains(&id) {
            return Err("must not repeat an option".into());
        }
        labels.push(id);
    }
    if labels.is_empty() || labels.len() > MAX_LABELS_PER_VALUE {
        return Err(format!(
            "must hold 1 to {MAX_LABELS_PER_VALUE} options (clear the value instead)"
        ));
    }
    Ok(labels)
}

/// An absolute `http(s)` URL without spaces or control characters.
fn parse_url(raw: &str) -> Result<String, String> {
    let url = raw.trim();
    let has_scheme = url.starts_with("https://") || url.starts_with("http://");
    let host_present = url
        .split("://")
        .nth(1)
        .is_some_and(|rest| !rest.is_empty() && !rest.starts_with('/'));
    let clean = !url
        .chars()
        .any(|character| character.is_whitespace() || character.is_control());
    if !(has_scheme && host_present && clean) || url.chars().count() > MAX_URL_CHARS {
        return Err("must be an http or https URL".into());
    }
    Ok(url.to_owned())
}

#[cfg(test)]
mod tests;
