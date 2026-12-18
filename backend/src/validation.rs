//! Collects field errors while parsing a request into validated values, plus
//! the text rules shared by several value types (names, descriptions).
//!
//! ```ignore
//! let mut validator = Validator::default();
//! let email = validator.check("email", Email::parse(&request.email));
//! let name = validator.check("display_name", DisplayName::parse(&request.display_name));
//! let (Some(email), Some(name)) = (email, name) else { return Err(validator.into_error()) };
//! ```

use std::collections::HashSet;

use uuid::Uuid;

use crate::error::{AppError, FieldError};

#[derive(Default)]
pub struct Validator {
    errors: Vec<FieldError>,
}

impl Validator {
    /// Records the error (if any) and returns the parsed value.
    pub fn check<T>(&mut self, field: &'static str, result: Result<T, String>) -> Option<T> {
        match result {
            Ok(value) => Some(value),
            Err(message) => {
                self.errors.push(FieldError { field, message });
                None
            }
        }
    }

    pub fn into_error(self) -> AppError {
        AppError::Validation(self.errors)
    }

    /// Whether any check has failed. Used by callers that need to collect
    /// several field errors before deciding what to do.
    pub fn has_errors(&self) -> bool {
        !self.errors.is_empty()
    }
}

/// Required one-line text (a name): trimmed, 1 to `max_chars` characters, no
/// control characters.
pub fn single_line_text(raw: &str, max_chars: usize) -> Result<String, String> {
    let text = raw.trim();
    if !(1..=max_chars).contains(&text.chars().count()) {
        return Err(format!("must be between 1 and {max_chars} characters"));
    }
    if text.chars().any(char::is_control) {
        return Err("must not contain control characters".into());
    }
    Ok(text.to_owned())
}

/// Optional free text (a description): trimmed, at most `max_chars`
/// characters, line breaks and tabs allowed. Blank text is `Ok(None)`.
pub fn optional_multi_line_text(raw: &str, max_chars: usize) -> Result<Option<String>, String> {
    let text = raw.trim();
    if text.is_empty() {
        return Ok(None);
    }
    if text.chars().count() > max_chars {
        return Err(format!("must be at most {max_chars} characters"));
    }
    let allowed = |character: char| !character.is_control() || matches!(character, '\n' | '\t');
    if !text.chars().all(allowed) {
        return Err("must not contain control characters".into());
    }
    Ok(Some(text.to_owned()))
}

/// A hex color `#rrggbb`, accepted in any case and returned lowercase.
pub fn hex_color(raw: &str) -> Result<String, String> {
    let color = raw.trim().to_ascii_lowercase();
    let valid = color.len() == 7
        && color.starts_with('#')
        && color[1..]
            .chars()
            .all(|character| character.is_ascii_hexdigit());
    if !valid {
        return Err("must be a hex color like #3b82f6".into());
    }
    Ok(color)
}

/// A requested order (for a reorder endpoint) must name every current id
/// exactly once.
pub fn is_complete_order(current: &[Uuid], requested: &[Uuid]) -> bool {
    let unique: HashSet<&Uuid> = requested.iter().collect();
    unique.len() == requested.len()
        && requested.len() == current.len()
        && current.iter().all(|id| unique.contains(id))
}

/// Serde helpers for dates in responses: `YYYY-MM-DD` text.
pub mod day_text {
    use serde::Serializer;
    use time::{Date, format_description::well_known::Iso8601};

    pub fn serialize<S: Serializer>(date: &Date, serializer: S) -> Result<S::Ok, S::Error> {
        let text = date
            .format(&Iso8601::DATE)
            .map_err(serde::ser::Error::custom)?;
        serializer.serialize_str(&text)
    }

    pub fn serialize_option<S: Serializer>(
        date: &Option<Date>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        match date {
            Some(date) => serialize(date, serializer),
            None => serializer.serialize_none(),
        }
    }
}
