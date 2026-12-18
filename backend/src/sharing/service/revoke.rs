//! Revoking one link or grant and dropping its cached resolution.

use uuid::Uuid;

use crate::{
    access::model::Feature,
    audit::{AuditAction, AuditContext},
    auth::{Authorized, require::ManageShares},
    error::{AppError, AppResult},
    http::extract::ClientInfo,
    sharing::{
        model::{ShareDetails, ShareKind, ShareTarget},
        repository,
    },
    workspaces::model::Viewer,
};

use super::{ShareService, manage_helpers::record};

impl ShareService {
    pub async fn revoke(
        &self,
        caller: &Authorized<ManageShares>,
        client: &ClientInfo,
        id: Uuid,
    ) -> AppResult<()> {
        let existing = repository::find(&self.db, id)
            .await?
            .ok_or(AppError::NotFound)?;
        let viewer = Viewer::of(&caller.session);
        if existing.created_by != caller.session.user.id && !viewer.sees_all {
            return Err(AppError::NotFound);
        }
        let details = ShareDetails::from_value(&existing.details.0);
        let target = ShareTarget {
            resource_type: existing.resource_type,
            resource_id: existing.resource_id,
            workspace_id: details.workspace_id.ok_or(AppError::NotFound)?,
            group_id: details.group_id,
            title: String::new(),
        };
        self.access
            .require_feature(target.workspace_id, Feature::Sharing)
            .await?;
        let action = match existing.kind {
            ShareKind::Link => AuditAction::ShareLinkRevoked,
            ShareKind::Grant => AuditAction::ShareGrantRevoked,
        };
        let mut tx = self.db.begin().await?;
        let revoked = repository::revoke(&mut *tx, id)
            .await?
            .ok_or(AppError::NotFound)?;
        record(
            &mut tx,
            AuditContext::user(caller.session.user.id, client),
            action,
            &target,
            existing.details.0,
        )
        .await?;
        tx.commit().await?;
        self.forget(&revoked).await;
        Ok(())
    }
}
