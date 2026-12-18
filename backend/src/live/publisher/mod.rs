//! Domain hooks that turn a change into notifications and live hints.
//!
//! Callers run these after their transaction commits, so a rolled-back change
//! never produces a notification.

mod events;
mod jobs;
mod notifications;

pub use jobs::LiveJobs;
