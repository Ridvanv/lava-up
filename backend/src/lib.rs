//! Lava Up backend: a modular monolith.
//!
//! - Infrastructure: `config`, `db`, `error`, `http`, `infra`, `telemetry`, `validation`.
//! - Shared: `pagination`, `progress`.
//! - Domain modules: `auth`, `users`, `audit`, `workspaces`, `groups`, `statuses`, `sprints`, `epics`, `tasks`.
//! - Wiring and lifecycle: `state`, `app`, `cli`, `maintenance`.

// The checked-in descriptor set generates view code that elides lifetimes and
// emits `allow` attributes without reasons. Do not let generated code fail the
// strict lint gates; hand-written code still needs a reason for every allow.
#![allow(
    elided_lifetimes_in_paths,
    clippy::allow_attributes_without_reason,
    reason = "generated Connect code"
)]

pub mod access;
pub mod ai;
pub mod app;
pub mod audit;
pub mod auth;
pub mod automations;
pub mod backup;
pub mod chat;
pub mod cli;
pub mod config;
pub mod dashboards;
pub mod db;
pub mod docs;
pub mod epics;
pub mod error;
pub mod groups;
pub mod http;
pub mod infra;
pub mod integrations;
pub mod jobs;
pub mod live;
pub mod maintenance;
pub mod pagination;
pub mod people;
pub mod planner;
pub mod prep_lists;
pub mod progress;
pub mod push;
pub mod reporting;
pub mod search;
pub mod settings;
pub mod sharing;
pub mod sprints;
pub mod state;
pub mod statuses;
pub mod tasks;
pub mod teams;
pub mod telemetry;
pub mod templates;
pub mod todo_lists;
pub mod users;
pub mod validation;
pub mod workspaces;

// Build-time generated ConnectRPC contract. The descriptor set is checked in,
// so no `buf`/`protoc` is needed to build the backend (see `build.rs`).
include!(concat!(env!("OUT_DIR"), "/_connectrpc.rs"));
