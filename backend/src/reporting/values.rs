use crate::tasks::values::parse_date;

use super::model::DateRange;

/// An overview export or date board may span at most one year. Bounded ranges
/// keep `generate_series` and the workbook predictable.
pub const MAX_DATE_RANGE_DAYS: i64 = 366;

/// Parses an inclusive `YYYY-MM-DD` range and checks its order and size.
pub fn parse_range(from: &str, to: &str) -> Result<DateRange, String> {
    let from = parse_date(from).map_err(|_| "must be a date like 2026-11-19".to_owned())?;
    let to = parse_date(to).map_err(|_| "must be a date like 2026-11-19".to_owned())?;
    if from > to {
        return Err("must be on or before 'to'".to_owned());
    }
    let days = i64::from(to.to_julian_day() - from.to_julian_day());
    if days > MAX_DATE_RANGE_DAYS {
        return Err(format!("must span at most {MAX_DATE_RANGE_DAYS} days"));
    }
    Ok(DateRange { from, to })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_reversed_and_unbounded_ranges() {
        assert!(parse_range("2026-11-20", "2026-11-19").is_err());
        assert!(parse_range("2025-01-01", "2026-11-19").is_err());
        assert!(parse_range("2026-11-19", "2026-11-19").is_ok());
    }
}
