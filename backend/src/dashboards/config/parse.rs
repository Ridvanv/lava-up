//! Turns a client's configuration object into the typed enum. The `kind`
//! column and the JSON tag must agree; a mismatch is a field error, not a
//! silently interpreted widget.

use serde_json::{Value, json};

use super::WidgetConfig;
use crate::{
    dashboards::model::WidgetKind,
    docs::{markdown, values::PageBody},
    error::{AppError, AppResult},
};

/// Parses and shape-checks a configuration for `kind`. Workspace id checks
/// happen later in the service, where the dashboard is known.
pub fn parse_config(kind: WidgetKind, raw: &Value) -> AppResult<WidgetConfig> {
    let Some(object) = raw.as_object() else {
        return Err(AppError::field("configuration", "must be a JSON object"));
    };
    if let Some(supplied) = object.get("kind")
        && supplied != &json!(kind.as_str())
    {
        return Err(AppError::field(
            "configuration.kind",
            "must match the widget kind",
        ));
    }
    let mut tagged = object.clone();
    tagged.insert("kind".to_owned(), json!(kind.as_str()));
    let config: WidgetConfig = serde_json::from_value(Value::Object(tagged)).map_err(|error| {
        AppError::field(
            "configuration",
            format!("is not valid for {}: {error}", kind.as_str()),
        )
    })?;
    if config.kind() != kind {
        return Err(AppError::field(
            "configuration.kind",
            "must match the widget kind",
        ));
    }
    check_shape(&config)?;
    Ok(config)
}

fn check_shape(config: &WidgetConfig) -> AppResult<()> {
    match config {
        WidgetConfig::TaskList { limit, filter, .. } => {
            if !(1..=50).contains(limit) {
                return Err(AppError::field(
                    "configuration.limit",
                    "must be between 1 and 50",
                ));
            }
            if filter.start_from > filter.start_to && filter.start_to.is_some() {
                return Err(AppError::field(
                    "configuration.filter.start_to",
                    "must be on or after start_from",
                ));
            }
            if filter.due_from > filter.due_to && filter.due_to.is_some() {
                return Err(AppError::field(
                    "configuration.filter.due_to",
                    "must be on or after due_from",
                ));
            }
            if let (Some(from), Some(to)) = (filter.window_from, filter.window_to)
                && from > to
            {
                return Err(AppError::field(
                    "configuration.filter.window_to",
                    "must be on or after window_from",
                ));
            }
            Ok(())
        }
        WidgetConfig::Note { markdown } => {
            PageBody::parse(markdown)
                .map_err(|message| AppError::field("configuration.markdown", message))?;
            let parsed = markdown::parse(markdown)
                .map_err(|error| AppError::field("configuration.markdown", error.message()))?;
            if !parsed.attachments.is_empty() || !parsed.tasks.is_empty() {
                return Err(AppError::field(
                    "configuration.markdown",
                    "note widgets cannot link to files or tasks",
                ));
            }
            Ok(())
        }
        _ => Ok(()),
    }
}
