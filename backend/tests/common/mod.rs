//! Shared integration-test harness: builds the real app with in-memory adapters
//! (or real Redis, for Redis tests) and a client that keeps cookies and the CSRF
//! token between requests.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "a panic in a test helper is a test failure"
)]
#![allow(
    dead_code,
    reason = "each test crate uses a different subset of the helpers"
)]

pub mod app;
pub mod attachments;
pub mod automations;
pub mod board;
pub mod checklists;
pub mod client;
pub mod coedit;
pub mod collaboration;
pub mod dashboards;
pub mod docs;
pub mod epics;
pub mod fields;
pub mod groups;
pub mod live;
pub mod recurrence;
pub mod reporting;
pub mod sharing;
pub mod sprints;
pub mod statuses;
pub mod tags;
pub mod tasks;
pub mod tracking;
pub mod two_factor;
pub mod workspaces;

use uuid::Uuid;

pub use app::TestApp;
pub use client::Client;

pub const PASSWORD: &str = "correct horse battery staple";

/// `PUT` path for changing a user's role.
pub fn role_path(id: impl std::fmt::Display) -> String {
    format!("/api/v1/users/{id}/role")
}

/// Redis for tests, from `REDIS_URL` (as in `.env`) or the docker compose default.
pub fn redis_url() -> String {
    std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://localhost:6379".into())
}

/// A unique key namespace, so parallel tests sharing one Redis never collide.
pub fn unique_namespace() -> String {
    format!("lavaup-test-{}", Uuid::now_v7())
}
