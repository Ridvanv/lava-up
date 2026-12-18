//! The workspace's name and colour.

use super::SettingsService;
use crate::{
    audit::{self, AuditAction, AuditContext, NewAuditEvent},
    error::{AppError, AppResult},
    settings::{
        model::{DEFAULT_COLOR, DEFAULT_NAME, normalize_color},
        repository::{self, ProfileRow},
    },
};

impl SettingsService {
    pub async fn profile(&self) -> AppResult<ProfileRow> {
        Ok(repository::profile(&self.db)
            .await?
            .unwrap_or_else(|| ProfileRow {
                name: DEFAULT_NAME.to_owned(),
                color: DEFAULT_COLOR.to_owned(),
                updated_at: time::OffsetDateTime::UNIX_EPOCH,
            }))
    }

    pub async fn save_profile(
        &self,
        ctx: AuditContext,
        name: &str,
        color: &str,
    ) -> AppResult<ProfileRow> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 80 {
            return Err(AppError::field("name", "must be 1 to 80 characters"));
        }
        let color = normalize_color(color)
            .ok_or_else(|| AppError::field("color", "must be a #rrggbb colour"))?;
        let mut tx = self.db.begin().await?;
        let row = repository::save_profile(&mut *tx, name, &color, ctx.actor_id).await?;
        audit::repository::record(
            &mut *tx,
            &NewAuditEvent::instance(ctx, AuditAction::WorkspaceProfileUpdated)
                .with_details(serde_json::json!({ "name": name, "color": color })),
        )
        .await?;
        tx.commit().await?;
        Ok(row)
    }
}
