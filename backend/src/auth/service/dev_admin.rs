//! The development admin: a known login for API tools, created at startup.
//!
//! Only runs when `DEV_ADMIN_EMAIL`/`DEV_ADMIN_PASSWORD` are set, which the
//! configuration refuses in production. It never changes an existing account,
//! so a password changed through the API stays changed. Lives in `auth`, like
//! account activation, because it sets a password.

use serde_json::json;

use super::AuthService;
use crate::{
    audit::{self, AuditAction, AuditContext, NewAuditEvent},
    auth::password::{self, Password},
    config::DevAdmin,
    error::{AppError, AppResult},
    users::{model::Role, repository},
};

const DISPLAY_NAME: &str = "Development Admin";

impl AuthService {
    /// Creates the active admin if no account uses the email yet.
    /// Returns `true` when it was created.
    pub async fn ensure_dev_admin(&self, admin: &DevAdmin) -> AppResult<bool> {
        if repository::find_by_email(&self.db, &admin.email)
            .await?
            .is_some()
        {
            return Ok(false);
        }
        let password = Password::parse(admin.password.clone()).map_err(|message| {
            AppError::Internal(anyhow::anyhow!("DEV_ADMIN_PASSWORD {message}"))
        })?;
        let password_hash = password::hash(&password).await?;

        let mut transaction = self.db.begin().await?;
        let user =
            repository::insert_invited(&mut *transaction, &admin.email, DISPLAY_NAME, Role::Admin)
                .await?;
        repository::activate(&mut *transaction, user.id, &password_hash).await?;
        let event = NewAuditEvent::new(AuditContext::system(), AuditAction::UserActivated, user.id)
            .with_details(json!({ "source": "development_seed", "role": Role::Admin }));
        audit::repository::record(&mut *transaction, &event).await?;
        transaction.commit().await?;

        tracing::warn!(user_id = %user.id, email = %admin.email,
            "development admin created (DEV_ADMIN_EMAIL); never use this in production");
        Ok(true)
    }
}
