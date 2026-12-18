use time::Month;

use super::*;
use crate::error::{AppError, AppResult};

fn day(year: i32, month: u8, day: u8) -> Date {
    Date::from_calendar_date(year, Month::try_from(month).unwrap(), day).unwrap()
}

fn rule(unit: Unit, every: i32) -> Rule {
    Rule::new(unit, every, None, None, None, None, day(2026, 1, 1)).unwrap()
}

#[test]
fn days_and_years_step_by_their_count() {
    assert_eq!(
        rule(Unit::Day, 7).next_after(day(2026, 11, 4)),
        Some(day(2026, 11, 11))
    );
    assert_eq!(
        rule(Unit::Year, 1).next_after(day(2026, 11, 4)),
        Some(day(2027, 11, 4))
    );
    // A leap day lands on the last day of February in other years.
    assert_eq!(
        rule(Unit::Year, 1).next_after(day(2028, 2, 29)),
        Some(day(2029, 2, 28))
    );
}

#[test]
fn weekly_rules_pick_their_weekdays_in_every_nth_week() {
    let monday_and_wednesday = Rule::new(
        Unit::Week,
        1,
        Some(vec![3, 1]),
        None,
        None,
        None,
        day(2026, 11, 2),
    )
    .unwrap();
    assert_eq!(monday_and_wednesday.weekdays, vec![1, 3]);
    assert_eq!(
        monday_and_wednesday.next_after(day(2026, 11, 4)),
        Some(day(2026, 11, 9))
    );

    let every_second_monday = Rule::new(
        Unit::Week,
        2,
        Some(vec![1]),
        None,
        None,
        None,
        day(2026, 11, 2),
    )
    .unwrap();
    assert_eq!(
        every_second_monday.next_after(day(2026, 11, 2)),
        Some(day(2026, 11, 16))
    );
}

#[test]
fn monthly_rules_clamp_to_the_month_end() {
    let month_end =
        Rule::new(Unit::Month, 1, None, Some(31), None, None, day(2026, 1, 31)).unwrap();
    assert_eq!(
        month_end.next_after(day(2026, 1, 31)),
        Some(day(2026, 2, 28))
    );
    assert_eq!(
        month_end.next_after(day(2026, 2, 28)),
        Some(day(2026, 3, 31))
    );

    let twentieth = Rule::new(Unit::Month, 1, None, Some(20), None, None, day(2026, 3, 5)).unwrap();
    assert_eq!(
        twentieth.next_after(day(2026, 3, 5)),
        Some(day(2026, 3, 20))
    );
    assert_eq!(
        twentieth.next_after(day(2026, 3, 20)),
        Some(day(2026, 4, 20))
    );
}

#[test]
fn past_dates_are_skipped_not_produced() {
    let daily = rule(Unit::Day, 1);
    assert_eq!(
        daily.next_on_or_after(day(2026, 1, 1), day(2026, 1, 10)),
        Some(day(2026, 1, 10))
    );
    assert_eq!(
        rule(Unit::Day, 3).next_on_or_after(day(2026, 1, 1), day(2026, 1, 10)),
        Some(day(2026, 1, 10))
    );
}

#[test]
fn ends_and_counts_bound_the_occurrences() {
    let capped = Rule::new(
        Unit::Day,
        1,
        None,
        None,
        Some(day(2026, 1, 3)),
        Some(2),
        day(2026, 1, 1),
    )
    .unwrap();
    assert!(capped.allows(day(2026, 1, 2), 2));
    assert!(!capped.allows(day(2026, 1, 4), 2));
    assert!(!capped.allows(day(2026, 1, 2), 3));
}

#[test]
fn invalid_rules_name_their_field() {
    let anchor = day(2026, 1, 1);
    let field = |result: AppResult<Rule>| match result {
        Err(AppError::Validation(errors)) => errors[0].field,
        _ => "ok",
    };
    assert_eq!(
        field(Rule::new(Unit::Day, 0, None, None, None, None, anchor)),
        "every"
    );
    assert_eq!(
        field(Rule::new(Unit::Week, 1, None, None, None, None, anchor)),
        "weekdays"
    );
    assert_eq!(
        field(Rule::new(
            Unit::Day,
            1,
            Some(vec![1]),
            None,
            None,
            None,
            anchor
        )),
        "weekdays"
    );
    assert_eq!(
        field(Rule::new(
            Unit::Week,
            1,
            Some(vec![8]),
            None,
            None,
            None,
            anchor
        )),
        "weekdays"
    );
    assert_eq!(
        field(Rule::new(Unit::Month, 1, None, None, None, None, anchor)),
        "month_day"
    );
    assert_eq!(
        field(Rule::new(
            Unit::Day,
            1,
            None,
            None,
            Some(anchor),
            None,
            anchor
        )),
        "ends_on"
    );
    assert_eq!(
        field(Rule::new(Unit::Day, 1, None, None, None, Some(0), anchor)),
        "max_occurrences"
    );
}
