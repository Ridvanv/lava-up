//! SQL for time entries, their totals and task estimates. No business rules
//! here. Timestamps of timers come from `clock_timestamp()`, read when each
//! statement runs, so a timer is never stamped before an entry it stops.

pub mod entries;
pub mod estimates;
pub mod totals;
