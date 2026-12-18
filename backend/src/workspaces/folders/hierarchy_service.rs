use std::collections::HashMap;
use uuid::Uuid;

use super::{
    hierarchy::{HierarchyFolder, HierarchyGroup, WorkspaceHierarchyResponse},
    repository,
};
use crate::{
    error::{AppError, AppResult},
    groups,
    workspaces::{self, model::Viewer},
};

pub async fn get_hierarchy(
    db: &sqlx::PgPool,
    viewer: Viewer,
    workspace_id: Uuid,
) -> AppResult<WorkspaceHierarchyResponse> {
    workspaces::repository::find_visible(db, workspace_id, viewer.user_id, viewer.sees_all)
        .await?
        .ok_or(AppError::NotFound)?;
    let folders =
        repository::list_visible(db, workspace_id, viewer.user_id, viewer.sees_all, false).await?;
    let groups = groups::repository::list_visible(
        db,
        workspace_id,
        viewer.user_id,
        viewer.sees_all,
        false,
        None,
        crate::pagination::PageRequest {
            after: None,
            limit: 100,
        },
    )
    .await?;
    // fetch all groups by paging - simple: loop
    let mut all_groups = groups;
    while all_groups.len() % 100 == 0 && !all_groups.is_empty() {
        let after = all_groups.last().map(|g| g.id);
        let page = crate::pagination::PageRequest { after, limit: 100 };
        let more = groups::repository::list_visible(
            db,
            workspace_id,
            viewer.user_id,
            viewer.sees_all,
            false,
            None,
            page,
        )
        .await?;
        if more.is_empty() {
            break;
        }
        all_groups.extend(more);
    }
    let planning_group_id = workspaces::planning::repository::group_of(db, workspace_id).await?;
    all_groups.retain(|group| Some(group.id) != planning_group_id);
    let group_ids: Vec<Uuid> = all_groups.iter().map(|g| g.id).collect();
    let link_rows = sqlx::query_file!(
        "queries/workspaces/folders/hierarchy_service/get_hierarchy.sql",
        &group_ids
    )
    .fetch_all(db)
    .await?;
    let mut links_by_group: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    for r in link_rows {
        links_by_group
            .entry(r.group_id)
            .or_default()
            .push(r.task_id);
    }
    let mut by_folder: HashMap<Option<Uuid>, Vec<HierarchyGroup>> = HashMap::new();
    for g in all_groups {
        let linked_task_ids = links_by_group.remove(&g.id).unwrap_or_default();
        let hg = HierarchyGroup {
            group: g.clone().into(),
            linked_task_ids,
        };
        by_folder.entry(g.folder_id).or_default().push(hg);
    }
    let mut folder_resps = Vec::new();
    for f in folders {
        folder_resps.push(HierarchyFolder {
            id: f.id,
            name: f.name,
            position: f.position,
            archived_at: f.archived_at,
            groups: by_folder.remove(&Some(f.id)).unwrap_or_default(),
        });
    }
    Ok(WorkspaceHierarchyResponse {
        workspace_id,
        is_team: workspaces::planning::repository::is_team(db, workspace_id).await?,
        planning_group_id,
        folders: folder_resps,
        root_groups: by_folder.remove(&None).unwrap_or_default(),
    })
}
