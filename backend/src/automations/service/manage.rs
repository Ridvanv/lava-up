//! Rule CRUD, run history and dry runs.

use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    workspaces::model::Viewer,
};

use super::super::{
    config::{AutomationConfig, validate_references},
    dto::{AutomationResponse, CreateAutomationRequest, PatchAutomationRequest},
    model::MAX_AUTOMATIONS_PER_GROUP,
    repository::automations as rows,
};
use super::{
    AutomationService,
    manage_reads::{find, lock_group, name},
};

impl AutomationService {
    /// Creates a rule in a visible, changeable group. The group row is locked
    /// so concurrent creations cannot exceed the per-group limit.
    pub async fn create(
        &self,
        viewer: Viewer,
        actor_id: Option<Uuid>,
        group_id: Uuid,
        body: CreateAutomationRequest,
    ) -> AppResult<AutomationResponse> {
        let mut transaction = self.db.begin().await?;
        let group = lock_group(self, &mut transaction, viewer, group_id).await?;
        if rows::count(&mut transaction, group_id).await? >= MAX_AUTOMATIONS_PER_GROUP {
            return Err(AppError::conflict(
                "A group may have at most 50 automations.",
            ));
        }
        let config = AutomationConfig {
            trigger: body.trigger,
            conditions: body.conditions,
            actions: body.actions,
        };
        config.validate()?;
        validate_references(
            &mut transaction,
            group_id,
            group.group.workspace_id,
            &config,
        )
        .await?;
        let name = name(body.name.as_str())?;
        let checkpoint = super::super::repository::activity::latest_id(&mut *transaction).await?;
        let rule = rows::insert(
            &mut *transaction,
            &rows::NewAutomation {
                group_id,
                name: &name,
                enabled: body.enabled,
                trigger: &config.trigger,
                conditions: &config.conditions,
                actions: &config.actions,
                created_by: actor_id,
                checkpoint,
            },
        )
        .await
        .map_err(rows::write_error)?;
        transaction.commit().await?;
        Ok(rule.into())
    }

    /// Lists a group's rules for anyone who can see the group.
    pub async fn list_group(
        &self,
        viewer: Viewer,
        group_id: Uuid,
    ) -> AppResult<Vec<AutomationResponse>> {
        let group = self.deps.groups.get(viewer, group_id).await?;
        self.access
            .require_feature(
                group.workspace_id,
                crate::access::model::Feature::Automations,
            )
            .await?;
        Ok(rows::list_group(&self.db, group_id)
            .await?
            .into_iter()
            .map(Into::into)
            .collect())
    }

    /// One rule, if its group is visible.
    pub async fn get(&self, viewer: Viewer, id: Uuid) -> AppResult<AutomationResponse> {
        let rule = find(&self.db, id).await?;
        let group = self.deps.groups.get(viewer, rule.group_id).await?;
        self.access
            .require_feature(
                group.workspace_id,
                crate::access::model::Feature::Automations,
            )
            .await?;
        Ok(rule.into())
    }

    /// Edits a rule. Missing patch fields are left untouched.
    pub async fn update(
        &self,
        viewer: Viewer,
        id: Uuid,
        body: PatchAutomationRequest,
    ) -> AppResult<AutomationResponse> {
        let mut transaction = self.db.begin().await?;
        let rule = find(&mut *transaction, id).await?;
        let group = lock_group(self, &mut transaction, viewer, rule.group_id).await?;
        let mut config = AutomationConfig {
            trigger: (*rule.trigger).clone(),
            conditions: (*rule.conditions).clone(),
            actions: (*rule.actions).clone(),
        };
        if let Some(value) = body.trigger {
            config.trigger = value.ok_or_else(|| AppError::field("trigger", "cannot be null"))?;
        }
        if let Some(value) = body.conditions {
            config.conditions =
                value.ok_or_else(|| AppError::field("conditions", "cannot be null"))?;
        }
        if let Some(value) = body.actions {
            config.actions = value.ok_or_else(|| AppError::field("actions", "cannot be null"))?;
        }
        config.validate()?;
        validate_references(
            &mut transaction,
            rule.group_id,
            group.group.workspace_id,
            &config,
        )
        .await?;
        let new_name = match body.name {
            Some(Some(raw)) => Some(name(&raw)?),
            Some(None) => return Err(AppError::field("name", "cannot be null")),
            None => None,
        };
        let enabled = match body.enabled {
            Some(Some(value)) => Some(value),
            Some(None) => return Err(AppError::field("enabled", "cannot be null")),
            None => None,
        };
        let updated = rows::update(
            &mut *transaction,
            id,
            new_name.as_deref(),
            enabled,
            &config.trigger,
            &config.conditions,
            &config.actions,
        )
        .await?
        .ok_or(AppError::NotFound)?;
        transaction.commit().await?;
        Ok(updated.into())
    }

    /// Enables or disables a rule without rewriting its configuration.
    pub async fn set_enabled(
        &self,
        viewer: Viewer,
        id: Uuid,
        enabled: bool,
    ) -> AppResult<AutomationResponse> {
        let mut transaction = self.db.begin().await?;
        let rule = find(&mut *transaction, id).await?;
        lock_group(self, &mut transaction, viewer, rule.group_id).await?;
        let updated = rows::set_enabled(&mut *transaction, id, enabled)
            .await?
            .ok_or(AppError::NotFound)?;
        transaction.commit().await?;
        Ok(updated.into())
    }

    /// Deletes a rule and its runs.
    pub async fn delete(&self, viewer: Viewer, id: Uuid) -> AppResult<()> {
        let mut transaction = self.db.begin().await?;
        let rule = find(&mut *transaction, id).await?;
        lock_group(self, &mut transaction, viewer, rule.group_id).await?;
        rows::delete(&mut *transaction, id).await?;
        transaction.commit().await?;
        Ok(())
    }
}
