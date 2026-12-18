//! Background-job wrapper that fans out notifications after the original
//! handler has committed its work.

use std::sync::Arc;

use anyhow::Context;
use uuid::Uuid;

use crate::{
    infra::BoxFuture,
    jobs::{self, Job},
    live::{repository, service::NotificationService},
};

/// Recurrence still creates the occurrence; live notifications fan out from
/// the committed row. Automation jobs are delegated when the service is wired.
pub struct LiveJobs {
    recurrence: Arc<dyn jobs::Handler>,
    notifications: NotificationService,
    automations: Option<Arc<dyn jobs::Handler>>,
    doc_sync: Option<Arc<dyn jobs::Handler>>,
    backup: Option<Arc<dyn jobs::Handler>>,
}

impl LiveJobs {
    pub fn new(recurrence: Arc<dyn jobs::Handler>, notifications: NotificationService) -> Self {
        Self {
            recurrence,
            notifications,
            automations: None,
            doc_sync: None,
            backup: None,
        }
    }

    /// Production and automation tests pass the same handler the CRUD service
    /// uses, so one worker covers every job kind.
    pub fn with_automations(
        recurrence: Arc<dyn jobs::Handler>,
        notifications: NotificationService,
        automations: Arc<dyn jobs::Handler>,
    ) -> Self {
        Self {
            recurrence,
            notifications,
            automations: Some(automations),
            doc_sync: None,
            backup: None,
        }
    }

    /// Adds the page-sync handler. Production uses `with_all`; tests
    /// that do not need page sync keep `with_automations`.
    pub fn with_doc_sync(
        recurrence: Arc<dyn jobs::Handler>,
        notifications: NotificationService,
        doc_sync: Arc<dyn jobs::Handler>,
    ) -> Self {
        Self {
            recurrence,
            notifications,
            automations: None,
            doc_sync: Some(doc_sync),
            backup: None,
        }
    }

    /// One worker for every job kind in the app.
    pub fn with_all(
        recurrence: Arc<dyn jobs::Handler>,
        notifications: NotificationService,
        automations: Arc<dyn jobs::Handler>,
        doc_sync: Arc<dyn jobs::Handler>,
    ) -> Self {
        Self {
            recurrence,
            notifications,
            automations: Some(automations),
            doc_sync: Some(doc_sync),
            backup: None,
        }
    }

    pub fn with_backup(mut self, backup: Arc<dyn jobs::Handler>) -> Self {
        self.backup = Some(backup);
        self
    }
}

impl jobs::Handler for LiveJobs {
    fn handle<'a>(&'a self, job: &'a Job) -> BoxFuture<'a, anyhow::Result<()>> {
        Box::pin(async move {
            match job {
                Job::RecurrenceOccurrence(occurrence) => {
                    // Delegate first: the occurrence row must exist and be
                    // committed before anyone is told about it.
                    self.recurrence.handle(job).await?;
                    let task_id = occurrence_task(
                        &self.notifications,
                        occurrence.series_id,
                        occurrence.occurrence_no,
                    )
                    .await?;
                    self.notifications.recurring_occurrence(task_id).await?;
                }
                Job::TimerReminder(reminder) => {
                    self.notifications.timer_reminder(reminder.entry_id).await?;
                }
                Job::AutomationActivity(_) | Job::AutomationDueDate(_) => {
                    if let Some(handler) = &self.automations {
                        handler.handle(job).await?;
                    }
                }
                Job::DocPageSync(_) => {
                    if let Some(handler) = &self.doc_sync {
                        handler.handle(job).await?;
                    }
                }
                Job::OneDriveBackup(_) => {
                    if let Some(handler) = &self.backup {
                        handler.handle(job).await?;
                    }
                }
            }
            Ok(())
        })
    }
}

async fn occurrence_task(
    notifications: &NotificationService,
    series_id: Uuid,
    occurrence_no: i32,
) -> anyhow::Result<Uuid> {
    repository::occurrence_task(&notifications.db, series_id, occurrence_no)
        .await?
        .context("recurrence job did not produce its task")
}
