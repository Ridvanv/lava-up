//! Sort orders of task lists.
//!
//! Lists are ordered by `(sort value, id)`. The sort value is an `i64`
//! derived from the chosen sort; [`TaskOrder::value_of`] computes it in Rust
//! for the cursor, and the list query computes the same value in SQL (see
//! `repository::listing`). Both must agree; the listing tests page through
//! every sort one row at a time to check that nothing is skipped or repeated.
//! Custom fields store their sort key with the value, so both sides read it.

use serde::Deserialize;
use time::Date;
use utoipa::ToSchema;
use uuid::Uuid;

use super::model::{Task, TaskPriority};
use crate::pagination::SortedCursor;

/// Allow-listed sort orders. Every order is ascending, ties broken by
/// creation order; tasks without the sorted-by value come last.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum TaskSort {
    /// Manual order among siblings (meaningful within one parent or among
    /// top-level tasks).
    Position,
    DueDate,
    StartDate,
    /// Urgent first, no priority last.
    Priority,
    /// Oldest first.
    Created,
    /// A custom field of the listed group, named by `sort_field_id`. Only
    /// number, date, checkbox and dropdown fields (by option order).
    Field,
}

/// Sort value of a task without the sorted-by date or priority.
const MISSING_LAST: i64 = i64::MAX;

impl TaskSort {
    /// The value the SQL query switches on.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Position => "position",
            Self::DueDate => "due_date",
            Self::StartDate => "start_date",
            Self::Priority => "priority",
            Self::Created => "created",
            Self::Field => "field",
        }
    }

    /// Stored in cursors, so a cursor only continues the sort it came from.
    pub fn tag(self) -> u8 {
        match self {
            Self::Position => 1,
            Self::DueDate => 2,
            Self::StartDate => 3,
            Self::Priority => 4,
            Self::Created => 5,
            // Shared by all fields: a cursor from one field's sort used with
            // another field's continues at a meaningless place, never fails.
            Self::Field => 6,
        }
    }

    /// The task's sort value for the built-in sorts (must match the SQL in
    /// `repository::listing`); custom fields are handled by [`TaskOrder`].
    fn builtin_value_of(self, task: &Task) -> i64 {
        match self {
            Self::Position => task.position,
            Self::DueDate => task.due_date.map_or(MISSING_LAST, days_since_epoch),
            Self::StartDate => task.start_date.map_or(MISSING_LAST, days_since_epoch),
            Self::Priority => task.priority.map_or(5, |priority| match priority {
                TaskPriority::Urgent => 1,
                TaskPriority::High => 2,
                TaskPriority::Normal => 3,
                TaskPriority::Low => 4,
            }),
            Self::Created | Self::Field => 0,
        }
    }
}

/// How a task list is ordered: a sort, and the field for `TaskSort::Field`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaskOrder {
    pub sort: TaskSort,
    /// Set exactly when `sort` is `Field`.
    pub field_id: Option<Uuid>,
}

impl TaskOrder {
    /// A built-in sort (not `Field`).
    pub fn by(sort: TaskSort) -> Self {
        Self {
            sort,
            field_id: None,
        }
    }

    pub fn tag(self) -> u8 {
        self.sort.tag()
    }

    /// The task's sort value. For a field, the sort key stored with the
    /// value (computed once by `FieldValue::sort_key`); tasks without a value
    /// come last.
    pub fn value_of(self, task: &Task) -> i64 {
        match (self.sort, self.field_id) {
            (TaskSort::Field, Some(field_id)) => task
                .fields
                .iter()
                .find(|stored| stored.field_id == field_id)
                .and_then(|stored| stored.sort_key)
                .unwrap_or(MISSING_LAST),
            (sort, _) => sort.builtin_value_of(task),
        }
    }

    pub fn cursor_of(self, task: &Task) -> SortedCursor {
        SortedCursor {
            value: self.value_of(task),
            id: task.id,
        }
    }
}

/// Julian day number of 1970-01-01.
const UNIX_EPOCH_JULIAN_DAY: i32 = 2_440_588;

/// Days since 1970-01-01 (negative before it), as `date - DATE '1970-01-01'` in SQL.
fn days_since_epoch(date: Date) -> i64 {
    i64::from(date.to_julian_day()) - i64::from(UNIX_EPOCH_JULIAN_DAY)
}

#[cfg(test)]
mod tests {
    use time::Month;

    use super::*;

    #[test]
    fn day_numbers_count_from_the_unix_epoch() {
        let date = |year, month, day| Date::from_calendar_date(year, month, day).unwrap();
        assert_eq!(days_since_epoch(date(1970, Month::January, 1)), 0);
        assert_eq!(days_since_epoch(date(1970, Month::January, 2)), 1);
        assert_eq!(days_since_epoch(date(1969, Month::December, 31)), -1);
    }

    #[test]
    fn every_sort_has_its_own_cursor_tag() {
        let sorts = [
            TaskSort::Position,
            TaskSort::DueDate,
            TaskSort::StartDate,
            TaskSort::Priority,
            TaskSort::Created,
            TaskSort::Field,
        ];
        let mut tags: Vec<u8> = sorts.iter().map(|sort| sort.tag()).collect();
        tags.sort_unstable();
        tags.dedup();
        assert_eq!(tags.len(), sorts.len());
    }
}
