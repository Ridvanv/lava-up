use std::sync::{Arc, OnceLock};

use sqlx::PgPool;
use uuid::Uuid;

use super::{
    archive::{build_archive, encrypt_archive, pg_dump, sha256_hex},
    model::BackupRun,
    onedrive, repository,
};
use crate::{
    audit::{AuditAction, AuditContext},
    config::Config,
    db,
    error::{AppError, AppResult},
    infra::storage::FileStore,
    settings::SettingsService,
};

const KIND: &str = "onedrive";
const ONE_RUNNING_INDEX: &str = "backup_runs_one_running_idx";

#[derive(Clone)]
pub struct OneDriveBackupService {
    pub(super) db: PgPool,
    config: Arc<Config>,
    files: Arc<dyn FileStore>,
    settings: SettingsService,
    http: OnceLock<reqwest::Client>,
}

impl OneDriveBackupService {
    pub fn new(
        db: PgPool,
        config: Arc<Config>,
        files: Arc<dyn FileStore>,
        settings: SettingsService,
    ) -> Self {
        Self {
            db,
            config,
            files,
            settings,
            http: OnceLock::new(),
        }
    }

    fn http(&self) -> &reqwest::Client {
        self.http.get_or_init(|| {
            reqwest::Client::builder()
                .user_agent("lava-up")
                .build()
                .unwrap_or_else(|_| reqwest::Client::new())
        })
    }

    /// Whether a backup can run with the settings in effect (workspace settings, else env).
    pub async fn is_configured(&self) -> AppResult<bool> {
        Ok(self.settings.onedrive().await?.is_configured())
    }

    /// Hours between scheduled backups with the settings in effect; 0 = on demand only.
    pub async fn interval_hours(&self) -> AppResult<u64> {
        let settings = self.settings.onedrive().await?;
        Ok(if settings.is_configured() {
            settings.interval_hours
        } else {
            0
        })
    }

    /// When the last scheduled or manual backup started, if any.
    pub async fn last_started(&self) -> AppResult<Option<time::OffsetDateTime>> {
        Ok(repository::list_runs(&self.db, 1)
            .await?
            .first()
            .map(|run| run.started_at))
    }

    pub async fn list_runs(&self, limit: i64) -> AppResult<Vec<BackupRun>> {
        Ok(repository::list_runs(&self.db, limit).await?)
    }

    /// Starts a backup in the background. `409` while another one is running.
    pub async fn trigger_manual(&self, context: AuditContext) -> AppResult<()> {
        if !self.is_configured().await? {
            return Err(AppError::conflict("OneDrive backup is not configured"));
        }
        let run = self.start_run(context, "manual").await?;
        let service = self.clone();
        tokio::spawn(async move {
            if let Err(error) = service.finish(context, run, "manual").await {
                tracing::error!(error = %error, "onedrive manual backup failed");
            }
        });
        Ok(())
    }

    /// One scheduled backup; skipped (not failed) while a manual one runs.
    pub async fn run_scheduled(&self) -> AppResult<()> {
        if !self.is_configured().await? {
            return Ok(());
        }
        let context = AuditContext::system();
        let run = match self.start_run(context, "scheduled").await {
            Ok(run) => run,
            Err(AppError::Conflict(_)) => {
                tracing::info!("scheduled backup skipped: another backup is running");
                return Ok(());
            }
            Err(error) => return Err(error),
        };
        self.finish(context, run, "scheduled").await
    }

    async fn start_run(&self, context: AuditContext, trigger: &str) -> AppResult<BackupRun> {
        repository::fail_stale_runs(&self.db, KIND).await?;
        let run = repository::insert_run(&self.db, Uuid::now_v7(), KIND)
            .await
            .map_err(|error| {
                if db::is_unique_violation(&error, ONE_RUNNING_INDEX) {
                    AppError::conflict("A backup is already running.")
                } else {
                    error.into()
                }
            })?;
        self.audit(
            context,
            AuditAction::OneDriveBackupStarted,
            serde_json::json!({"run_id": run.id, "trigger": trigger}),
        )
        .await?;
        Ok(run)
    }

    pub(super) async fn build_and_upload(
        &self,
        run_id: &Uuid,
    ) -> AppResult<(String, usize, serde_json::Value)> {
        let settings = self.settings.onedrive().await?;
        let (Some(token), Some(key)) = (
            settings.access_token.as_deref(),
            settings.encryption_key.as_ref(),
        ) else {
            return Err(AppError::conflict("OneDrive backup is not configured"));
        };
        let folder = settings.folder.as_str();
        if folder.trim().is_empty() {
            return Err(AppError::conflict("OneDrive backup missing folder path"));
        }
        let dump = pg_dump(&self.config.database_url).await?;
        let manifest = self.attachment_manifest().await?;
        let archive = build_archive(&dump, &manifest, &self.files).await?;
        drop(dump);
        let encrypted = encrypt_archive(key, archive)?;
        let stamp = time::OffsetDateTime::now_utc()
            .format(&time::format_description::well_known::Rfc3339)
            .unwrap_or_else(|_| "unknown".into())
            .replace(':', "-");
        let name = format!("lavaup-backup-{stamp}-{run_id}.tar.gz.enc");
        let details =
            serde_json::json!({"sha256": sha256_hex(&encrypted), "attachments": manifest.len()});
        let size = encrypted.len();
        onedrive::upload(self.http(), token, folder, &name, encrypted).await?;
        Ok((
            format!("{}/{}", folder.trim_end_matches('/'), name),
            size,
            details,
        ))
    }

    async fn attachment_manifest(&self) -> AppResult<Vec<(String, String)>> {
        let rows = sqlx::query_file!("queries/backup/service/attachment_manifest.sql")
            .fetch_all(&self.db)
            .await?;
        Ok(rows
            .into_iter()
            .map(|row| (row.storage_key, row.file_name))
            .collect())
    }
}
