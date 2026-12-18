//! REST still owns page metadata and the stored body; these tests drive the
//! unary RPCs with real `yrs` documents and read updates from `Watch`.

#![allow(
    clippy::unwrap_used,
    reason = "a panic in an assertion helper is a test failure"
)]

mod common;

#[path = "coedit/access.rs"]
mod access;
#[path = "coedit/awareness.rs"]
mod awareness;
#[path = "coedit/convergence.rs"]
mod convergence;
#[path = "coedit/fixture.rs"]
mod fixture;
#[path = "coedit/limits.rs"]
mod limits;
#[path = "coedit/snapshots.rs"]
mod snapshots;
#[path = "coedit/text.rs"]
mod text;
