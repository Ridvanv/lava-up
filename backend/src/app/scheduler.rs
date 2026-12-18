use std::time::Duration;

use super::App;

/// How often the scheduler looks at the backup settings (they can change at runtime).
const CHECK_EVERY: Duration = Duration::from_secs(15 * 60);

impl App {
    /// Queues a scheduled OneDrive backup once per interval. The interval and whether backups
    /// are connected come from workspace settings (else env) on every check, so connecting or
    /// changing the schedule in the settings page needs no restart.
    pub(super) fn spawn_onedrive_backup_scheduler(&self) {
        let db = self.db.clone();
        let backups = self.state.onedrive_backup.clone();
        let shutdown = self.shutdown.clone();
        self.tasks.spawn(async move {
            let mut ticker = tokio::time::interval(CHECK_EVERY);
            ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
            loop {
                tokio::select! { () = shutdown.cancelled() => break, _ = ticker.tick() => {} }
                let hours = match backups.interval_hours().await {
                    Ok(0) => continue,
                    Ok(hours) => hours,
                    Err(error) => {
                        tracing::error!(error = %error, "backup schedule could not be read");
                        continue;
                    }
                };
                let now = time::OffsetDateTime::now_utc();
                let period = i64::try_from(hours.saturating_mul(3600)).unwrap_or(i64::MAX);
                let due = match backups.last_started().await {
                    Ok(Some(last)) => (now - last).whole_seconds() >= period,
                    Ok(None) => true,
                    Err(error) => {
                        tracing::error!(error = %error, "last backup could not be read");
                        continue;
                    }
                };
                if !due {
                    continue;
                }
                // Job keys are unique forever: one key per interval slot queues each slot once.
                let slot = now.unix_timestamp() / period.max(1);
                let job = crate::jobs::Job::OneDriveBackup(crate::jobs::OneDriveBackupJob {
                    trigger: crate::jobs::OneDriveBackupTrigger::Scheduled,
                });
                let key = format!("onedrive-backup-scheduled-{hours}h-{slot}");
                if let Err(error) = crate::jobs::enqueue(&db, &job, &key, Some(now)).await {
                    tracing::error!("failed to enqueue onedrive backup: {error}");
                }
            }
        });
    }
}
