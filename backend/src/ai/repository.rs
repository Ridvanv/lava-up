//! The stored AI provider settings (`integrations.ai_settings`, one row).

use sqlx::PgExecutor;
use time::OffsetDateTime;
use uuid::Uuid;

/// The AI provider settings; `None` until an admin saves them.
#[derive(Debug, Clone)]
pub struct AiRow {
    pub provider: String,
    pub model: Option<String>,
    pub api_key_ciphertext: Option<Vec<u8>>,
    pub api_key_hint: Option<String>,
    pub updated_at: OffsetDateTime,
}

pub async fn ai(db: impl PgExecutor<'_>) -> Result<Option<AiRow>, sqlx::Error> {
    sqlx::query_file_as!(AiRow, "queries/settings/ai.sql")
        .fetch_optional(db)
        .await
}

pub async fn save_ai(
    db: impl PgExecutor<'_>,
    provider: &str,
    model: Option<&str>,
    api_key_ciphertext: Option<&[u8]>,
    api_key_hint: Option<&str>,
    actor: Option<Uuid>,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/settings/save_ai.sql",
        provider,
        model,
        api_key_ciphertext,
        api_key_hint,
        actor
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn clear_ai(db: impl PgExecutor<'_>) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/settings/clear_ai.sql")
        .execute(db)
        .await?;
    Ok(())
}
