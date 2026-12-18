use sqlx::types::Json;
use uuid::Uuid;

use crate::{
    audit::{AuditAction, AuditContext},
    auth::{Authorized, require::ManageShares},
    db,
    error::{AppError, AppResult},
    http::extract::ClientInfo,
    infra::token,
    sharing::{
        dto::{CreateGrantRequest, CreateLinkRequest, LinkCreatedResponse, ShareResponse},
        model::{NewShare, ShareKind, ShareListing},
        repository,
    },
    users::{model::UserStatus, repository as users_repository},
    workspaces::model::Viewer,
};

use super::{
    ShareService,
    manage_helpers::{details_value, record},
};

const ACTIVE_GRANT_INDEX: &str = "shares_active_grant_key";

impl ShareService {
    pub async fn create_link(
        &self,
        caller: &Authorized<ManageShares>,
        client: &ClientInfo,
        request: &CreateLinkRequest,
    ) -> AppResult<LinkCreatedResponse> {
        let command = request.parse()?;
        let actor = caller.session.user.id;
        let context = AuditContext::user(actor, client);
        let target = self
            .visible_target(
                Viewer::of(&caller.session),
                command.resource_type,
                command.resource_id,
            )
            .await?;
        let generated = token::generate()?;
        let details = Json(details_value(&target, None)?);

        let mut tx = self.db.begin().await?;
        let share = repository::insert(
            &mut *tx,
            &NewShare {
                kind: ShareKind::Link,
                resource_type: target.resource_type,
                resource_id: target.resource_id,
                token_hash: Some(&generated.hash),
                grantee_id: None,
                expires_at: command.expires_at,
                created_by: actor,
                details: &details.0,
            },
        )
        .await?;
        record(
            &mut tx,
            context,
            AuditAction::ShareLinkCreated,
            &target,
            details.0,
        )
        .await?;
        tx.commit().await?;

        self.cache_share(&self.link_key(&generated.hash), &share)
            .await;
        Ok(LinkCreatedResponse {
            id: share.id,
            token: generated.token,
            resource_type: share.resource_type,
            resource_id: share.resource_id,
            scope: share.scope,
            expires_at: share.expires_at,
            created_at: share.created_at,
        })
    }

    pub async fn create_grant(
        &self,
        caller: &Authorized<ManageShares>,
        client: &ClientInfo,
        request: &CreateGrantRequest,
    ) -> AppResult<ShareResponse> {
        let (command, email) = request.parse()?;
        let actor = caller.session.user.id;
        let context = AuditContext::user(actor, client);
        let target = self
            .visible_target(
                Viewer::of(&caller.session),
                command.resource_type,
                command.resource_id,
            )
            .await?;
        let grantee = users_repository::find_by_email(&self.db, email.as_str())
            .await?
            .filter(|user| user.status == UserStatus::Active)
            .ok_or_else(|| AppError::field("grantee_email", "must name an active account"))?;
        let details = Json(details_value(&target, Some(grantee.id))?);

        let mut tx = self.db.begin().await?;
        let share = repository::insert(
            &mut *tx,
            &NewShare {
                kind: ShareKind::Grant,
                resource_type: target.resource_type,
                resource_id: target.resource_id,
                token_hash: None,
                grantee_id: Some(grantee.id),
                expires_at: command.expires_at,
                created_by: actor,
                details: &details.0,
            },
        )
        .await
        .map_err(|error| {
            if db::is_unique_violation(&error, ACTIVE_GRANT_INDEX) {
                AppError::conflict("This account already has access to the resource.")
            } else {
                error.into()
            }
        })?;
        record(
            &mut tx,
            context,
            AuditAction::ShareGrantCreated,
            &target,
            details.0.clone(),
        )
        .await?;
        tx.commit().await?;

        let key = self.grant_key(grantee.id, share.resource_type, share.resource_id);
        self.cache_share(&key, &share).await;
        Ok(ShareListing {
            share,
            grantee_email: Some(email.into_inner()),
        }
        .into())
    }

    /// Non-admins see only the shares they created; admins see all of them.
    /// No raw token hash is ever returned.
    pub async fn list(
        &self,
        caller: &Authorized<ManageShares>,
        resource_type: crate::sharing::model::ShareResourceType,
        resource_id: Uuid,
    ) -> AppResult<Vec<ShareResponse>> {
        let viewer = Viewer::of(&caller.session);
        self.visible_target(viewer, resource_type, resource_id)
            .await?;
        let actor = caller.session.user.id;
        let shares = repository::list(&self.db, resource_type, resource_id).await?;
        Ok(shares
            .into_iter()
            .filter(|listing| viewer.sees_all || listing.share.created_by == actor)
            .map(Into::into)
            .collect())
    }
}
