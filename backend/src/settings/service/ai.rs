//! The AI provider: Anthropic or OpenAI, an optional model and the API key (stored encrypted).

use super::{MAX_SECRET, SettingsService};
use crate::{
    ai::{
        dto::{AiSettingsResponse, AiStatusResponse, UpdateAiSettingsRequest},
        model::{AiConfig, AiProvider},
        repository,
    },
    audit::AuditContext,
    error::{AppError, AppResult},
    settings::cipher::hint,
};

const AI_KEY: &str = "ai.api_key";

/// A model name as providers spell them: letters, digits and `.-_:/`.
fn valid_model(model: &str) -> bool {
    !model.is_empty()
        && model.len() <= 100
        && model
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | ':' | '/'))
}

impl SettingsService {
    /// The AI settings for the settings sheet (admins).
    pub async fn ai_settings(&self) -> AppResult<AiSettingsResponse> {
        let row = repository::ai(&self.db).await?;
        let provider = row
            .as_ref()
            .and_then(|row| AiProvider::parse(&row.provider));
        let model = row.as_ref().and_then(|row| row.model.clone());
        let hint = row.as_ref().and_then(|row| row.api_key_hint.as_deref());
        Ok(AiSettingsResponse {
            configured: provider.is_some() && model.is_some() && hint.is_some(),
            provider,
            model,
            api_key: Self::secret_state(hint, false),
        })
    }

    /// Whether AI features work, for everyone.
    pub async fn ai_status(&self) -> AppResult<AiStatusResponse> {
        let settings = self.ai_settings().await?;
        Ok(AiStatusResponse {
            configured: settings.configured,
            provider: settings.provider,
            model: settings.model,
        })
    }

    /// What AI requests use right now; `None` until a provider and key are saved.
    pub async fn ai_config(&self) -> AppResult<Option<AiConfig>> {
        let Some(row) = repository::ai(&self.db).await? else {
            return Ok(None);
        };
        let Some(provider) = AiProvider::parse(&row.provider) else {
            return Ok(None);
        };
        let Some(model) = row.model else {
            return Ok(None);
        };
        let Some(api_key) = self.secret(AI_KEY, row.api_key_ciphertext.as_deref())? else {
            return Ok(None);
        };
        Ok(Some(AiConfig {
            provider,
            model,
            api_key,
        }))
    }

    /// The key to list `provider`'s models with: the one given, or the stored one when it
    /// belongs to that provider.
    pub async fn ai_key_for(
        &self,
        provider: AiProvider,
        given: Option<&str>,
    ) -> AppResult<Option<String>> {
        if let Some(key) = given.map(str::trim).filter(|key| !key.is_empty()) {
            if key.len() > MAX_SECRET {
                return Err(AppError::field("api_key", "is too long"));
            }
            return Ok(Some(key.to_owned()));
        }
        let Some(row) = repository::ai(&self.db).await? else {
            return Ok(None);
        };
        if row.provider != provider.as_str() {
            return Ok(None);
        }
        self.secret(AI_KEY, row.api_key_ciphertext.as_deref())
    }

    pub async fn update_ai(
        &self,
        ctx: AuditContext,
        req: UpdateAiSettingsRequest,
    ) -> AppResult<()> {
        let current = repository::ai(&self.db).await?;
        let model = req
            .model
            .as_deref()
            .map(str::trim)
            .filter(|model| !model.is_empty());
        if model.is_some_and(|model| !valid_model(model)) {
            return Err(AppError::field("model", "is not a model name"));
        }
        let api_key = req
            .api_key
            .as_deref()
            .map(str::trim)
            .filter(|key| !key.is_empty());
        if api_key.is_some_and(|key| key.len() > MAX_SECRET) {
            return Err(AppError::field("api_key", "is too long"));
        }
        // A key belongs to one provider: switching providers needs a new key.
        let same_provider = current
            .as_ref()
            .is_some_and(|row| row.provider == req.provider.as_str());
        let (ciphertext, key_hint) = match api_key {
            Some(key) => (Some(self.encrypt(AI_KEY, key)?), Some(hint(key))),
            None if same_provider && !req.clear_api_key => current
                .map(|row| (row.api_key_ciphertext, row.api_key_hint))
                .unwrap_or_default(),
            None => (None, None),
        };
        let mut tx = self.db.begin().await?;
        repository::save_ai(
            &mut *tx,
            req.provider.as_str(),
            model,
            ciphertext.as_deref(),
            key_hint.as_deref(),
            ctx.actor_id,
        )
        .await?;
        self.record(
            &mut tx,
            ctx,
            "ai",
            serde_json::json!({
                "provider": req.provider.as_str(),
                "model": model,
                "api_key_set": key_hint.is_some(),
            }),
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Removes the provider and key: AI features are off until saved again.
    pub async fn clear_ai(&self, ctx: AuditContext) -> AppResult<()> {
        let mut tx = self.db.begin().await?;
        repository::clear_ai(&mut *tx).await?;
        self.record(&mut tx, ctx, "ai_disconnected", serde_json::json!({}))
            .await?;
        tx.commit().await?;
        Ok(())
    }
}
