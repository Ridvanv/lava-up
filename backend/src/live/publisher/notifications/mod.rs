//! Turns committed domain changes into stored notifications.
//!
//! Inherent impls are split by subject so every file stays small.

mod automations;
mod jobs;
mod sprints;
mod tasks;
