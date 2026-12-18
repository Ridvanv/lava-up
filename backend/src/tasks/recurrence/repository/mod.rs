//! SQL for recurrence series and the link from a task to its series. No
//! business rules here. The copy of an occurrence lives in `copy`, and the
//! workspace's schedule helpers in `schedule`.

pub mod copy;
mod link;
pub mod schedule;
mod series;

pub use link::{OccurrenceLink, occurrence_link};
pub use series::{NewSeries, advance, attach, find, insert, lock, of_task, stop, update_rule};
