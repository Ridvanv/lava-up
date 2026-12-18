//! Changing a user's role, and the rule that an active admin must always remain.

use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use super::AuthService;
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
    /// Takes effect on the user's next request; their sessions stay valid.
    /// Setting the role the user already has changes nothing.
    pub async fn change_role(
        &self,
        context: AuditContext,
        id: Uuid,
        new_role: Role,
    ) -> AppResult<User> {
        let mut transaction = self.db.begin().await?;
        let active_admins = lock_active_admins(&mut transaction).await?;
        let current = repository::find_by_id_for_update(&mut *transaction, id)
            .await?
            .ok_or(AppError::NotFound)?;
        if current.role == new_role {
            return Ok(current);
        }
        if current.role == Role::Admin && current.status == UserStatus::Active {
            ensure_another_admin_remains(&active_admins, id)?;
        }
        let user = repository::update_role(&mut *transaction, id, new_role)
            .await?
            .ok_or(AppError::NotFound)?;
        let event = NewAuditEvent::new(context, AuditAction::UserRoleChanged, id)
            .with_details(json!({ "from": current.role, "to": new_role }));
        audit::repository::record(&mut *transaction, &event).await?;
        // Cached sessions carry the old role.
        let cached = sessions::active_token_hashes(&mut *transaction, id).await?;
        transaction.commit().await?;
        self.session_cache.invalidate(&cached).await;

        tracing::info!(user_id = %id, actor_id = ?context.actor_id, from = ?current.role,
            to = ?new_role, "role changed");
        Ok(user)
    }
}

/// Locks every active admin row and returns their ids.
///
/// Call it first in the transaction, before locking the target user. Taking locks
/// in one fixed order (admins by id, then the target) means two admins changing
/// each other at the same time wait for each other instead of deadlocking, and
/// the second one checks the last-admin rule against the first one's result.
pub(super) async fn lock_active_admins(connection: &mut PgConnection) -> AppResult<Vec<Uuid>> {
    Ok(repository::lock_active_admins(connection).await?)
}

/// Fails with `409` if `admin_id` is the only active admin.
pub(super) fn ensure_another_admin_remains(
    active_admins: &[Uuid],
    admin_id: Uuid,
) -> AppResult<()> {
    if active_admins.iter().all(|id| *id == admin_id) {
        return Err(AppError::conflict("At least one active admin must remain."));
    }
    Ok(())
}
