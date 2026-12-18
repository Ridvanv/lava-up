//! Date parameters of the task lists.

use crate::{
    tasks::{
        filter::{DateRange, DateWindow},
        values::parse_date,
    },
    validation::Validator,
};

/// Parses an inclusive range from `(field name, raw value)` pairs; `from`
/// must not be after `to`.
pub(super) fn date_range(
    validator: &mut Validator,
    (from_field, from): (&'static str, Option<&str>),
    (to_field, to): (&'static str, Option<&str>),
) -> Option<DateRange> {
    let from = match from {
        Some(raw) => validator.check(from_field, parse_date(raw)).map(Some),
        None => Some(None),
    };
    let to = match to {
        Some(raw) => validator.check(to_field, parse_date(raw)).map(Some),
        None => Some(None),
    };
    let range = DateRange {
        from: from?,
        to: to?,
    };
    if let (Some(from), Some(to)) = (range.from, range.to)
        && from > to
    {
        return validator.check(to_field, Err(format!("must be on or after {from_field}")));
    }
    Some(range)
}

/// A calendar window: both ends or neither (`None`).
pub(super) fn date_window(
    validator: &mut Validator,
    from: Option<&str>,
    to: Option<&str>,
) -> Option<Option<DateWindow>> {
    let range = date_range(validator, ("window_from", from), ("window_to", to))?;
    match (range.from, range.to) {
        (Some(from), Some(to)) => Some(Some(DateWindow { from, to })),
        (None, None) => Some(None),
        _ => validator.check(
            "window_to",
            Err("window_from and window_to must be given together".into()),
        ),
    }
}
