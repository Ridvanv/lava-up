//! Account access administration (`users.manage`): deactivating and
//! reactivating accounts, and revoking a user's sessions. Lives in `auth`
//! because it ends sessions in the same transaction as the account change.

use serde_json::json;
use uuid::Uuid;

use super::{
    AuthService,
    roles::{ensure_another_admin_remains, lock_active_admins},
};
use crate::{
    audit::{self, AuditAction, AuditContext, NewAuditEvent},
    auth::repository as sessions,
    error::{AppError, AppResult},
    users::{
        model::{Role, User, UserStatus},
        repository,
    },
};

impl AuthService {
    /// Blocks login and immediately ends all of the user's sessions.
    /// Deactivating an already deactivated user changes nothing.
    pub async fn deactivate(&self, context: AuditContext, id: Uuid) -> AppResult<User> {
        if context.actor_id == Some(id) {
            return Err(AppError::conflict(
                "You cannot deactivate your own account.",
            ));
        }

        let mut transaction = self.db.begin().await?;
        let active_admins = lock_active_admins(&mut transaction).await?;
        let user = repository::find_by_id_for_update(&mut *transaction, id)
            .await?
            .ok_or(AppError::NotFound)?;
        if user.status == UserStatus::Deactivated {
            return Ok(user);
        }
        if user.role == Role::Admin {
            ensure_another_admin_remains(&active_admins, id)?;
        }
        let user = repository::deactivate(&mut *transaction, id)
            .await?
            .ok_or(AppError::NotFound)?;
        let revoked = sessions::revoke_all_sessions(&mut *transaction, id, None).await?;
        repository::delete_tokens_for_user(&mut *transaction, id).await?;
        let push_invalidated =
            crate::push::repository::invalidate_all_for_user(&mut *transaction, id).await?;
        let event = NewAuditEvent::new(context, AuditAction::UserDeactivated, id)
            .with_details(json!({ "revoked_sessions": revoked.len(), "push_devices_invalidated": push_invalidated }));
        audit::repository::record(&mut *transaction, &event).await?;
        transaction.commit().await?;
        self.session_cache.invalidate(&revoked).await;

        tracing::info!(user_id = %id, actor_id = ?context.actor_id, revoked = revoked.len(),
            "user deactivated");
        Ok(user)
    }

    /// Lets a deactivated user back in. Users who never set a password return to `invited`.
    pub async fn reactivate(&self, context: AuditContext, id: Uuid) -> AppResult<User> {
        let mut transaction = self.db.begin().await?;
        let current = repository::find_by_id_for_update(&mut *transaction, id)
            .await?
            .ok_or(AppError::NotFound)?;
        if current.status != UserStatus::Deactivated {
            return Err(AppError::conflict(
                "Only deactivated users can be reactivated.",
            ));
        }
        let user = repository::reactivate(&mut *transaction, id)
            .await?
            .ok_or(AppError::NotFound)?;
        let event = NewAuditEvent::new(context, AuditAction::UserReactivated, id)
            .with_details(json!({ "status": user.status }));
        audit::repository::record(&mut *transaction, &event).await?;
        transaction.commit().await?;

        tracing::info!(user_id = %id, actor_id = ?context.actor_id, status = ?user.status,
            "user reactivated");
        Ok(user)
    }

    /// Signs the user out everywhere without changing their account.
    pub async fn revoke_sessions(&self, context: AuditContext, id: Uuid) -> AppResult<()> {
        let mut transaction = self.db.begin().await?;
        repository::find_by_id_for_update(&mut *transaction, id)
            .await?
            .ok_or(AppError::NotFound)?;
        let revoked = sessions::revoke_all_sessions(&mut *transaction, id, None).await?;
        let push_invalidated =
            crate::push::repository::invalidate_all_for_user(&mut *transaction, id).await?;
        let event = NewAuditEvent::new(context, AuditAction::SessionsRevoked, id)
            .with_details(json!({ "revoked": revoked.len(), "reason": "admin", "push_devices_invalidated": push_invalidated }));
        audit::repository::record(&mut *transaction, &event).await?;
        transaction.commit().await?;
        self.session_cache.invalidate(&revoked).await;

        tracing::info!(user_id = %id, actor_id = ?context.actor_id, revoked = revoked.len(),
            "sessions revoked by admin");
        Ok(())
    }
}
