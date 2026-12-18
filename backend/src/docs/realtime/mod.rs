//! Yjs-compatible co-editing of doc pages over the Connect
//! RPC channel. Updates are append-only; REST still owns page metadata.

mod crdt;
mod jobs;
mod repository;
mod service;
mod subscriptions;

use std::{collections::HashMap, sync::Mutex, time::Instant};

use time::OffsetDateTime;
use uuid::Uuid;

pub use jobs::DocSyncJobs;
pub use service::{AwarenessState, DocRealtimeService};

/// How often a merged snapshot is written, in updates.
pub const SNAPSHOT_EVERY: i64 = 10;
/// Co-edited Markdown is checked shortly after edits stop arriving.
pub const SYNC_DELAY_SECONDS: i64 = 2;
/// Accepted updates per editor connection in one rolling second.
pub const UPDATES_PER_SECOND: usize = 20;
/// Enough for a 1 MiB update encoded as base64 in Connect JSON plus framing,
/// while REST keeps its much smaller 64 KiB limit.
pub const MAX_RPC_BODY_BYTES: usize = 2 * crdt::MAX_UPDATE_BYTES;

/// Per-process rate windows. Fan-out is in-process too, so this stays local.
#[derive(Default)]
pub struct UpdateLimits {
    windows: Mutex<HashMap<Uuid, Vec<Instant>>>,
}

impl UpdateLimits {
    /// Returns false when this connection has exceeded its one-second budget.
    pub fn allow(&self, connection: Uuid) -> bool {
        let now = Instant::now();
        let mut windows = self
            .windows
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let entries = windows.entry(connection).or_default();
        entries.retain(|at| now.duration_since(*at).as_secs() < 1);
        if entries.len() >= UPDATES_PER_SECOND {
            return false;
        }
        entries.push(now);
        true
    }
}

/// A page with the metadata needed for authorization and fan-out.
#[derive(Debug, Clone, Copy)]
pub struct PageContext {
    pub doc_id: Uuid,
    pub workspace_id: Uuid,
    pub archived: bool,
}

impl PageContext {
    /// The next job time, kept here so every caller uses the same delay.
    pub fn sync_at() -> OffsetDateTime {
        OffsetDateTime::now_utc() + time::Duration::seconds(SYNC_DELAY_SECONDS)
    }
}
