//! Reads and writes of the workspace profile and the stored integration settings.

use sqlx::PgExecutor;
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct ProfileRow {
    pub name: String,
    pub color: String,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone, Default)]
pub struct GitHubRow {
    pub token_ciphertext: Option<Vec<u8>>,
    pub token_hint: Option<String>,
    pub webhook_secret_ciphertext: Option<Vec<u8>>,
    pub webhook_secret_hint: Option<String>,
    pub default_owner: Option<String>,
    pub default_repo: Option<String>,
    pub updated_at: Option<OffsetDateTime>,
}

#[derive(Debug, Clone, Default)]
pub struct OneDriveRow {
    pub access_token_ciphertext: Option<Vec<u8>>,
    pub access_token_hint: Option<String>,
    pub encryption_key_ciphertext: Option<Vec<u8>>,
    pub folder: Option<String>,
    pub interval_hours: Option<i32>,
    pub updated_at: Option<OffsetDateTime>,
}

/// Firebase Cloud Messaging; `enabled` and `project_id` left `None` fall back to the environment.
#[derive(Debug, Clone, Default)]
pub struct FcmRow {
    pub enabled: Option<bool>,
    pub project_id: Option<String>,
    pub service_account_ciphertext: Option<Vec<u8>>,
    pub client_email: Option<String>,
    pub updated_at: Option<OffsetDateTime>,
}

#[derive(Debug, Clone)]
pub struct SpaceRepoRow {
    pub workspace_id: Uuid,
    pub workspace_name: String,
    pub repo_owner: String,
    pub repo_name: String,
}

#[derive(Debug, Clone)]
pub struct DeliveryRow {
    pub id: Uuid,
    pub event: String,
    pub signature_ok: bool,
    pub received_at: OffsetDateTime,
    pub processed_at: Option<OffsetDateTime>,
    pub error: Option<String>,
}

pub async fn profile(db: impl PgExecutor<'_>) -> Result<Option<ProfileRow>, sqlx::Error> {
    sqlx::query_file_as!(ProfileRow, "queries/settings/profile.sql")
        .fetch_optional(db)
        .await
}

pub async fn save_profile(
    db: impl PgExecutor<'_>,
    name: &str,
    color: &str,
    actor: Option<Uuid>,
) -> Result<ProfileRow, sqlx::Error> {
    sqlx::query_file_as!(
        ProfileRow,
        "queries/settings/save_profile.sql",
        name,
        color,
        actor
    )
    .fetch_one(db)
    .await
}

pub async fn github(db: impl PgExecutor<'_>) -> Result<GitHubRow, sqlx::Error> {
    let row = sqlx::query_file!("queries/settings/github.sql")
        .fetch_optional(db)
        .await?;
    Ok(row.map_or_else(GitHubRow::default, |row| GitHubRow {
        token_ciphertext: row.token_ciphertext,
        token_hint: row.token_hint,
        webhook_secret_ciphertext: row.webhook_secret_ciphertext,
        webhook_secret_hint: row.webhook_secret_hint,
        default_owner: row.default_owner,
        default_repo: row.default_repo,
        updated_at: Some(row.updated_at),
    }))
}

pub async fn save_github(
    db: impl PgExecutor<'_>,
    row: &GitHubRow,
    actor: Option<Uuid>,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/settings/save_github.sql",
        row.token_ciphertext.as_deref(),
        row.token_hint.as_deref(),
        row.webhook_secret_ciphertext.as_deref(),
        row.webhook_secret_hint.as_deref(),
        row.default_owner.as_deref(),
        row.default_repo.as_deref(),
        actor
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn onedrive(db: impl PgExecutor<'_>) -> Result<OneDriveRow, sqlx::Error> {
    let row = sqlx::query_file!("queries/settings/onedrive.sql")
        .fetch_optional(db)
        .await?;
    Ok(row.map_or_else(OneDriveRow::default, |row| OneDriveRow {
        access_token_ciphertext: row.access_token_ciphertext,
        access_token_hint: row.access_token_hint,
        encryption_key_ciphertext: row.encryption_key_ciphertext,
        folder: row.folder,
        interval_hours: row.interval_hours,
        updated_at: Some(row.updated_at),
    }))
}

pub async fn save_onedrive(
    db: impl PgExecutor<'_>,
    row: &OneDriveRow,
    actor: Option<Uuid>,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/settings/save_onedrive.sql",
        row.access_token_ciphertext.as_deref(),
        row.access_token_hint.as_deref(),
        row.encryption_key_ciphertext.as_deref(),
        row.folder.as_deref(),
        row.interval_hours,
        actor
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn fcm(db: impl PgExecutor<'_>) -> Result<FcmRow, sqlx::Error> {
    let row = sqlx::query_file!("queries/settings/fcm.sql")
        .fetch_optional(db)
        .await?;
    Ok(row.map_or_else(FcmRow::default, |row| FcmRow {
        enabled: row.enabled,
        project_id: row.project_id,
        service_account_ciphertext: row.service_account_ciphertext,
        client_email: row.client_email,
        updated_at: Some(row.updated_at),
    }))
}

pub async fn save_fcm(
    db: impl PgExecutor<'_>,
    row: &FcmRow,
    actor: Option<Uuid>,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/settings/save_fcm.sql",
        row.enabled,
        row.project_id.as_deref(),
        row.service_account_ciphertext.as_deref(),
        row.client_email.as_deref(),
        actor
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn space_repo(
    db: impl PgExecutor<'_>,
    workspace_id: Uuid,
) -> Result<Option<(String, String)>, sqlx::Error> {
    Ok(
        sqlx::query_file!("queries/settings/space_repo.sql", workspace_id)
            .fetch_optional(db)
            .await?
            .map(|row| (row.repo_owner, row.repo_name)),
    )
}

pub async fn space_repos(db: impl PgExecutor<'_>) -> Result<Vec<SpaceRepoRow>, sqlx::Error> {
    sqlx::query_file_as!(SpaceRepoRow, "queries/settings/space_repos.sql")
        .fetch_all(db)
        .await
}

pub async fn set_space_repo(
    db: impl PgExecutor<'_>,
    workspace_id: Uuid,
    owner: &str,
    repo: &str,
    actor: Option<Uuid>,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/settings/set_space_repo.sql",
        workspace_id,
        owner,
        repo,
        actor
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn clear_space_repo(
    db: impl PgExecutor<'_>,
    workspace_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/settings/clear_space_repo.sql", workspace_id)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn recent_deliveries(
    db: impl PgExecutor<'_>,
    limit: i64,
) -> Result<Vec<DeliveryRow>, sqlx::Error> {
    sqlx::query_file_as!(DeliveryRow, "queries/settings/recent_deliveries.sql", limit)
        .fetch_all(db)
        .await
}
