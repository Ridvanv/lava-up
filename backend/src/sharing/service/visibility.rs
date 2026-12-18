//! Manager-side resource checks for creating shares.
//!
//! A share can only be created for a resource the caller already sees through
//! its normal module service. Archived resources are rejected: a share would
//! otherwise be unusable immediately, and liveness would depend on restoration.

use crate::{
    access::model::Feature,
    error::{AppError, AppResult},
    sharing::model::{ShareResourceType, ShareTarget},
    workspaces::model::Viewer,
};

use super::ShareService;

impl ShareService {
    pub(super) async fn visible_target(
        &self,
        viewer: Viewer,
        resource_type: ShareResourceType,
        resource_id: uuid::Uuid,
    ) -> AppResult<ShareTarget> {
        let target = match resource_type {
            ShareResourceType::Workspace => {
                let workspace = self.workspaces.get(viewer, resource_id).await?;
                ensure_live(
                    workspace.is_archived(),
                    "Archived workspaces cannot be shared.",
                )?;
                ShareTarget {
                    resource_type,
                    resource_id,
                    workspace_id: workspace.id,
                    group_id: None,
                    title: workspace.name,
                }
            }
            ShareResourceType::Group => {
                let group = self.groups.get(viewer, resource_id).await?;
                ensure_live(group.is_archived(), "Archived groups cannot be shared.")?;
                ShareTarget {
                    resource_type,
                    resource_id,
                    workspace_id: group.workspace_id,
                    group_id: Some(group.id),
                    title: group.name,
                }
            }
            ShareResourceType::Task => {
                let task = self.tasks.get(viewer, resource_id).await?;
                ensure_live(task.is_archived(), "Archived tasks cannot be shared.")?;
                ShareTarget {
                    resource_type,
                    resource_id,
                    workspace_id: task.workspace_id,
                    group_id: Some(task.group_id),
                    title: task.title,
                }
            }
            ShareResourceType::Doc => {
                let doc = self.docs.get(viewer, resource_id).await?;
                ensure_live(doc.is_archived(), "Archived docs cannot be shared.")?;
                ShareTarget {
                    resource_type,
                    resource_id,
                    workspace_id: doc.workspace_id,
                    group_id: doc.group_id,
                    title: doc.name,
                }
            }
            ShareResourceType::DocPage => {
                let page = self.docs.get_page(viewer, resource_id).await?;
                ensure_live(page.is_archived(), "Archived pages cannot be shared.")?;
                let doc = crate::docs::repository::docs::find(&self.db, page.doc_id)
                    .await?
                    .ok_or(AppError::NotFound)?;
                ensure_live(
                    doc.is_archived(),
                    "Pages of an archived doc cannot be shared.",
                )?;
                ShareTarget {
                    resource_type,
                    resource_id,
                    workspace_id: doc.workspace_id,
                    group_id: doc.group_id,
                    title: page.title,
                }
            }
            ShareResourceType::Sprint => {
                let sprint = self.sprints.get(viewer, resource_id).await?;
                let group = self.groups.get(viewer, sprint.group_id).await?;
                ensure_live(
                    group.is_archived(),
                    "Sprints of an archived list cannot be shared.",
                )?;
                ShareTarget {
                    resource_type,
                    resource_id,
                    workspace_id: group.workspace_id,
                    group_id: Some(group.id),
                    title: sprint.name,
                }
            }
        };
        self.access
            .require_feature(target.workspace_id, Feature::Sharing)
            .await?;
        if matches!(
            resource_type,
            ShareResourceType::Doc | ShareResourceType::DocPage
        ) {
            self.access
                .require_feature(target.workspace_id, Feature::Docs)
                .await?;
        }
        Ok(target)
    }
}

fn ensure_live(archived: bool, message: &'static str) -> AppResult<()> {
    if archived {
        Err(AppError::conflict(message))
    } else {
        Ok(())
    }
}
