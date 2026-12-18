//! Management writes: role caps, field visibility and feature gates.

use serde_json::json;
use std::collections::HashSet;
use uuid::Uuid;

use crate::{
    audit::{self, AuditAction, AuditContext, NewAuditEvent},
    error::{AppError, AppResult},
    users::repository as users_repository,
};

use super::AccessService;
use crate::access::{
    model::{
        Feature, FeatureState, FeaturesUpdate, FieldVisibilityEntry, FieldVisibilityUpdate,
        MemberRoleResponse, RoleUpdate,
    },
    repository,
};

impl AccessService {
    /// Changes one member's cap. The global role is never touched.
    pub async fn set_member_role(
        &self,
        context: AuditContext,
        workspace_id: Uuid,
        user_id: Uuid,
        update: RoleUpdate,
    ) -> AppResult<MemberRoleResponse> {
        let mut tx = self.db.begin().await?;
        let old = repository::member_role(&mut *tx, workspace_id, user_id)
            .await?
            .ok_or(AppError::NotFound)?;
        let user = users_repository::find_by_id(&mut *tx, user_id)
            .await?
            .ok_or(AppError::NotFound)?;
        if !repository::set_member_role(&mut *tx, workspace_id, user_id, update.workspace_role)
            .await?
        {
            return Err(AppError::NotFound);
        }
        let event = NewAuditEvent::for_workspace(
            context,
            AuditAction::WorkspaceMemberRoleChanged,
            workspace_id,
        )
        .with_target_user(user_id)
        .with_details(json!({
            "old": old.name(),
            "new": update.workspace_role.name(),
        }));
        audit::repository::record(&mut *tx, &event).await?;
        tx.commit().await?;
        self.cache
            .delete(&[self.cache.key("auth", &format!("session_user:{user_id}"))])
            .await;
        Ok(MemberRoleResponse {
            user_id,
            global_role: user.role,
            workspace_role: update.workspace_role,
            permissions: super::super::permission::effective(
                user.role,
                Some(update.workspace_role),
            ),
        })
    }

    pub async fn field_entries(&self, workspace_id: Uuid) -> AppResult<Vec<FieldVisibilityEntry>> {
        Ok(repository::field_entries(&self.db, workspace_id).await?)
    }

    /// Changing visibility never deletes values; callers simply stop seeing them.
    pub async fn set_field_visibility(
        &self,
        context: AuditContext,
        workspace_id: Uuid,
        update: FieldVisibilityUpdate,
    ) -> AppResult<()> {
        let mut tx = self.db.begin().await?;
        if repository::field_workspace(&mut *tx, update.field_id).await? != Some(workspace_id) {
            return Err(AppError::NotFound);
        }
        let entries = repository::field_entries(&mut *tx, workspace_id).await?;
        let old = entries
            .iter()
            .find(|entry| entry.field_id == update.field_id)
            .ok_or(AppError::NotFound)?
            .visibility;
        if !repository::set_field_visibility(&mut *tx, update.field_id, update.visibility).await? {
            return Err(AppError::NotFound);
        }
        let event = NewAuditEvent::for_workspace(
            context,
            AuditAction::FieldVisibilityChanged,
            workspace_id,
        )
        .with_details(json!({
            "field_id": update.field_id,
            "old": old.name(),
            "new": update.visibility.name(),
        }));
        audit::repository::record(&mut *tx, &event).await?;
        let group_id = entries
            .iter()
            .find(|entry| entry.field_id == update.field_id)
            .map(|entry| entry.group_id);
        tx.commit().await?;
        if let Some(group_id) = group_id {
            self.cache
                .delete(&[self.cache.key("fields", &group_id.to_string())])
                .await;
        }
        Ok(())
    }

    pub async fn feature_states(&self, workspace_id: Uuid) -> AppResult<Vec<FeatureState>> {
        Ok(repository::feature_states(&self.db, workspace_id).await?)
    }

    /// The request must contain exactly one state for every known feature.
    pub async fn set_features(
        &self,
        context: AuditContext,
        workspace_id: Uuid,
        update: FeaturesUpdate,
    ) -> AppResult<Vec<FeatureState>> {
        let seen: HashSet<Feature> = update.features.iter().map(|state| state.feature).collect();
        if seen.len() != Feature::ALL.len()
            || !Feature::ALL.iter().all(|feature| seen.contains(feature))
        {
            return Err(AppError::field(
                "features",
                "name every feature exactly once",
            ));
        }
        let mut tx = self.db.begin().await?;
        for state in &update.features {
            repository::set_feature(&mut *tx, workspace_id, state.feature, state.enabled).await?;
        }
        let event = NewAuditEvent::for_workspace(
            context,
            AuditAction::FeatureGateChanged,
            workspace_id,
        )
        .with_details(json!({
            "features": update.features.iter()
                .map(|state| json!({ "feature": state.feature.name(), "enabled": state.enabled }))
                .collect::<Vec<_>>(),
        }));
        audit::repository::record(&mut *tx, &event).await?;
        tx.commit().await?;
        self.feature_states(workspace_id).await
    }
}
