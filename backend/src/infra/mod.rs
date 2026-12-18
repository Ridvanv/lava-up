//! Infrastructure adapters used by the domain modules.
//!
//! Anything outside Postgres sits behind a small trait (port) with swappable
//! implementations (adapters), so tests can replace them.

pub mod cache;
pub mod mailer;
pub mod rate_limit;
pub mod redis;
pub mod storage;
pub mod token;

use std::{future::Future, pin::Pin};

/// A boxed, sendable future. Lets async trait methods be used through `dyn Trait`.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
