//! Saved dashboards, typed widget configuration, and data recomputed
//! for each viewer. REST owns the saved rows; every number is read from the
//! same persisted task data the reporting endpoints use.

#![allow(
    clippy::unwrap_used,
    reason = "a panic in an assertion helper is a test failure"
)]

mod common;

#[path = "dashboards/access.rs"]
mod access;
#[path = "dashboards/crud/mod.rs"]
mod crud;
#[path = "dashboards/data/mod.rs"]
mod data;
#[path = "dashboards/docs.rs"]
mod docs;
#[path = "dashboards/limits.rs"]
mod limits;
