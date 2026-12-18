//! REST owns the stored rows and every write; `Watch` only reports what REST
//! already committed. These tests exercise both surfaces through the real app.

#![allow(
    clippy::unwrap_used,
    reason = "a panic in an assertion helper is a test failure"
)]

mod common;

#[path = "live/docs.rs"]
mod docs;
#[path = "live/hooks.rs"]
mod hooks;
#[path = "live/rest.rs"]
mod rest;
#[path = "live/stream.rs"]
mod stream;
