//! Background jobs: work that runs after the request that caused it, in a
//! separate transaction, with retries. Jobs live in Postgres (`jobs`) and an
//! in-process worker runs them; there is no message broker.
//!
//! A job is enqueued in the same transaction as the change that needs it, so
//! a committed change never loses its job. Handlers are idempotent: a job can
//! run twice if its lease expires while a handler is still running.

mod model;
mod repository;
mod worker;

pub use model::{
    AutomationActivityJob, AutomationDueDateJob, DocPageSyncJob, Job, JobKind, OccurrenceJob,
    OneDriveBackupJob, OneDriveBackupTrigger, TimerReminderJob,
};
pub use repository::enqueue;
pub use worker::{Handler, RunReport, prune_finished, run_pending, spawn};
