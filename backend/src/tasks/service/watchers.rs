//! Watchers (following a task) and a task's activity history. Anyone who
//! can see the task reads them; members of its group follow and unfollow it
//! themselves. Creators, assignees and commenters follow automatically.

use uuid::Uuid;

use super::TaskService;
use crate::{
    db,
    error::{AppError, AppResult},
    pagination::PageRequest,
    tasks::repository::{
        activity::{self, ActivityEntry},
        watchers::{self, WATCHER_GROUP_MEMBER_FOREIGN_KEY, Watcher},
    },
    workspaces::model::Viewer,
};

impl TaskService {
    /// The task's watchers. `404` if the task is not visible.
    pub async fn watchers(&self, viewer: Viewer, id: Uuid) -> AppResult<Vec<Watcher>> {
        self.get(viewer, id).await?;
        Ok(watchers::list(&self.db, id).await?)
    }

    /// The caller follows the task (archived ones too). Only members of the
    /// task's group can (`409`); following twice changes nothing.
    pub async fn watch(&self, viewer: Viewer, id: Uuid) -> AppResult<Vec<Watcher>> {
        let task = self.get(viewer, id).await?;
        watchers::add(&self.db, id, task.group_id, viewer.user_id)
            .await
            .map_err(|error| {
                if db::is_foreign_key_violation(&error, WATCHER_GROUP_MEMBER_FOREIGN_KEY) {
                    AppError::conflict("Only members of the task's group can watch it.")
                } else {
                    error.into()
                }
            })?;
        Ok(watchers::list(&self.db, id).await?)
    }

    /// The caller stops following the task (a no-op if they did not).
    pub async fn unwatch(&self, viewer: Viewer, id: Uuid) -> AppResult<Vec<Watcher>> {
        self.get(viewer, id).await?;
        watchers::remove(&self.db, id, viewer.user_id).await?;
        Ok(watchers::list(&self.db, id).await?)
    }

    /// The task's history, oldest first. `404` if the task is not visible.
    /// Manager-only field changes are redacted for callers who cannot see them.
    pub async fn activity(
        &self,
        viewer: Viewer,
        id: Uuid,
        page: PageRequest,
    ) -> AppResult<Vec<ActivityEntry>> {
        let task = self.get(viewer, id).await?;
        let mut entries = activity::list(&self.db, id, page).await?;
        let include_manager =
            crate::access::enforce::include_manager_fields(&self.db, viewer, task.workspace_id)
                .await?;
        if !include_manager {
            let visible: std::collections::HashSet<Uuid> =
                crate::access::repository::visible_field_ids(&self.db, task.workspace_id, false)
                    .await?
                    .into_iter()
                    .collect();
            for entry in &mut entries {
                if entry.kind == crate::tasks::model::ActivityKind::FieldChanged
                    && let Some(field_id) = entry
                        .details
                        .get("field_id")
                        .and_then(|v| v.as_str())
                        .and_then(|s| Uuid::parse_str(s).ok())
                    && !visible.contains(&field_id)
                {
                    entry.details = serde_json::json!({ "field_id": field_id, "redacted": true });
                }
            }
        }
        Ok(entries)
    }
}
