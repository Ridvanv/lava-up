//! Job types. Each kind has a typed payload; the database stores the kind as
//! an enum and the payload as a JSON object.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

/// A unit of background work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Job {
    /// Creates occurrence `occurrence_no` of a recurring task's series.
    RecurrenceOccurrence(OccurrenceJob),
    /// Reminds the owner of a timer that has been running for a long time.
    TimerReminder(TimerReminderJob),
    /// Matches a rule against one recorded task activity entry.
    AutomationActivity(AutomationActivityJob),
    /// Checks due-date triggers for one workspace on one local day.
    AutomationDueDate(AutomationDueDateJob),
    /// Merges a co-edited page, updates search and writes a snapshot when due.
    DocPageSync(DocPageSyncJob),
    /// Upload encrypted backup to OneDrive.
    OneDriveBackup(OneDriveBackupJob),
}

/// Which running timer to check when the reminder is due.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimerReminderJob {
    pub entry_id: Uuid,
}

/// Which occurrence to create, for which rule version (see `schedule_version`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct OccurrenceJob {
    pub series_id: Uuid,
    pub occurrence_no: i32,
    pub schedule_version: i32,
}

/// One recorded task change for automations to inspect.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutomationActivityJob {
    pub activity_id: Uuid,
}

/// A workspace-local day to scan for due-date triggers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutomationDueDateJob {
    pub workspace_id: Uuid,
    /// `YYYY-MM-DD`, kept as text so the payload stays a simple JSON object.
    pub day: String,
}

/// A page whose co-edited Markdown needs checking, indexing and compaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocPageSyncJob {
    pub page_id: Uuid,
}

/// Scheduled/manual OneDrive backup run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct OneDriveBackupJob {
    pub trigger: OneDriveBackupTrigger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OneDriveBackupTrigger {
    Scheduled,
    Manual,
}

/// The `job_kind` enum in the database.
#[derive(Debug, Clone, Copy, PartialEq, Eq, sqlx::Type)]
#[sqlx(type_name = "ops.job_kind", rename_all = "snake_case")]
pub enum JobKind {
    RecurrenceOccurrence,
    TimerReminder,
    AutomationActivity,
    AutomationDueDate,
    DocPageSync,
    OneDriveBackup,
}

impl Job {
    pub fn kind(&self) -> JobKind {
        match self {
            Self::RecurrenceOccurrence(_) => JobKind::RecurrenceOccurrence,
            Self::TimerReminder(_) => JobKind::TimerReminder,
            Self::AutomationActivity(_) => JobKind::AutomationActivity,
            Self::AutomationDueDate(_) => JobKind::AutomationDueDate,
            Self::DocPageSync(_) => JobKind::DocPageSync,
            Self::OneDriveBackup(_) => JobKind::OneDriveBackup,
        }
    }

    pub fn payload(&self) -> Value {
        match self {
            Self::RecurrenceOccurrence(job) => json!({
                "series_id": job.series_id,
                "occurrence_no": job.occurrence_no,
                "schedule_version": job.schedule_version,
            }),
            Self::TimerReminder(job) => json!({ "entry_id": job.entry_id }),
            Self::AutomationActivity(job) => json!({ "activity_id": job.activity_id }),
            Self::AutomationDueDate(job) => json!({
                "workspace_id": job.workspace_id,
                "day": job.day,
            }),
            Self::DocPageSync(job) => json!({ "page_id": job.page_id }),
            Self::OneDriveBackup(job) => json!({ "trigger": job.trigger }),
        }
    }

    /// Rebuilds a job from its stored kind and payload. An error means the
    /// payload does not match the kind.
    pub fn decode(kind: JobKind, payload: Value) -> Result<Self, serde_json::Error> {
        Ok(match kind {
            JobKind::RecurrenceOccurrence => {
                Self::RecurrenceOccurrence(serde_json::from_value(payload)?)
            }
            JobKind::TimerReminder => Self::TimerReminder(serde_json::from_value(payload)?),
            JobKind::AutomationActivity => {
                Self::AutomationActivity(serde_json::from_value(payload)?)
            }
            JobKind::AutomationDueDate => Self::AutomationDueDate(serde_json::from_value(payload)?),
            JobKind::DocPageSync => Self::DocPageSync(serde_json::from_value(payload)?),
            JobKind::OneDriveBackup => Self::OneDriveBackup(serde_json::from_value(payload)?),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn automation_jobs_round_trip() {
        let jobs = [
            Job::AutomationActivity(AutomationActivityJob {
                activity_id: Uuid::now_v7(),
            }),
            Job::AutomationDueDate(AutomationDueDateJob {
                workspace_id: Uuid::now_v7(),
                day: "2026-11-27".into(),
            }),
        ];
        for job in jobs {
            let decoded = Job::decode(job.kind(), job.payload()).expect("valid payload");
            assert_eq!(decoded, job);
        }
    }
}
