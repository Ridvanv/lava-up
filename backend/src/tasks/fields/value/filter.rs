//! List filters on custom fields, parsed into the keys stored with values.

use serde_json::Value;
use uuid::Uuid;

use super::FieldValue;
use crate::tasks::fields::model::FieldKind;

/// What a task list filter on a field compares against.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldFilterValue {
    /// The stored match key of the value (every kind but labels).
    MatchKey(String),
    /// One chosen option of a labels value.
    LabelOption(Uuid),
}

/// Parses the raw text of a list filter (`field_value`) for a field of
/// `kind`, into the same canonical form the stored values have.
pub fn parse_filter(kind: FieldKind, raw: &str) -> Result<FieldFilterValue, String> {
    if kind == FieldKind::Labels {
        return Uuid::parse_str(raw.trim())
            .map(FieldFilterValue::LabelOption)
            .map_err(|_| "must be an option id".to_owned());
    }
    let json = match kind {
        FieldKind::Number => Value::from(
            raw.trim()
                .parse::<f64>()
                .map_err(|_| "must be a number".to_owned())?,
        ),
        FieldKind::Checkbox => Value::from(
            raw.trim()
                .parse::<bool>()
                .map_err(|_| "must be true or false".to_owned())?,
        ),
        _ => Value::from(raw),
    };
    let value = FieldValue::parse(kind, &json)?;
    value
        .match_key()
        .map(FieldFilterValue::MatchKey)
        .ok_or_else(|| "cannot be filtered by value".to_owned())
}
