//! Recording the outcome of one backup run (run row and audit events).

use super::{OneDriveBackupService, model::BackupRun, repository};
use crate::{
    audit::{self, AuditAction, AuditContext, NewAuditEvent},
    error::AppResult,
};

impl OneDriveBackupService {
    pub(super) async fn finish(
        &self,
        context: AuditContext,
        run: BackupRun,
        trigger: &str,
    ) -> AppResult<()> {
        match self.build_and_upload(&run.id).await {
            Ok((object_name, bytes, details)) => {
                let size = i64::try_from(bytes).unwrap_or(i64::MAX);
                repository::finish_run(
                    &self.db,
                    run.id,
                    true,
                    Some(&object_name),
                    Some(size),
                    None,
                    details,
                )
                .await?;
                let details = serde_json::json!({"run_id": run.id, "object_name": object_name, "bytes": bytes, "trigger": trigger});
                self.audit(context, AuditAction::OneDriveBackupCompleted, details)
                    .await
            }
            Err(error) => {
                let message = error.to_string();
                repository::finish_run(
                    &self.db,
                    run.id,
                    false,
                    None,
                    None,
                    Some(&message),
                    serde_json::json!({"trigger": trigger}),
                )
                .await?;
                let details = serde_json::json!({"run_id": run.id, "error": "backup failed", "trigger": trigger});
                if let Err(audit_error) = self
                    .audit(context, AuditAction::OneDriveBackupFailed, details)
                    .await
                {
                    tracing::warn!(error = %audit_error, "failed to record backup failure audit");
                }
                Err(error)
            }
        }
    }

    pub(super) async fn audit(
        &self,
        context: AuditContext,
        action: AuditAction,
        details: serde_json::Value,
    ) -> AppResult<()> {
        let event = NewAuditEvent {
            context,
            action,
            target_user_id: None,
            workspace_id: None,
            group_id: None,
            details,
        };
        audit::repository::record(&self.db, &event).await?;
        Ok(())
    }
}
