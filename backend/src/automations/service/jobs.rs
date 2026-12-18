//! The worker handler used by both production and integration tests.

use crate::{
    infra::BoxFuture,
    jobs::{self, Job},
};

use super::AutomationService;

impl jobs::Handler for AutomationService {
    fn handle<'a>(&'a self, job: &'a Job) -> BoxFuture<'a, anyhow::Result<()>> {
        match job {
            Job::AutomationActivity(activity) => Box::pin(self.run_activity(activity.activity_id)),
            Job::AutomationDueDate(scan) => {
                Box::pin(self.scan_due_date(scan.workspace_id, &scan.day))
            }
            // Recurrence and timer jobs stay with their own handlers.
            _ => Box::pin(async { Ok(()) }),
        }
    }
}
