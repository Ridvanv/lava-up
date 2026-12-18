//! Reading tasks: one task, a group's list, a task's subtasks, "my tasks"
//! group.

use uuid::Uuid;

use super::TaskService;
use crate::{
    error::{AppError, AppResult},
    groups,
    pagination::SortedPageRequest,
    tasks::{
        filter::{ParentFilter, RequestedFieldFilter, TaskFilter},
        model::Task,
        order::TaskOrder,
        repository::{
            self,
            listing::{self, ListScope},
        },
        values::parse_task_key,
    },
    workspaces::{self, model::Viewer},
};

impl TaskService {
    pub async fn get(&self, viewer: Viewer, id: Uuid) -> AppResult<Task> {
        let Some(task) = repository::find(&self.db, id).await? else {
            return Err(AppError::NotFound);
        };
        self.ensure_group_visible(viewer, task.group_id).await?;
        let include_manager =
            crate::access::enforce::include_manager_fields(&self.db, viewer, task.workspace_id)
                .await?;
        repository::find_with_visibility(&self.db, id, include_manager)
            .await?
            .ok_or(AppError::NotFound)
    }
    /// filter or field sort must name an active field of this group (`422`).
    pub async fn list(
        &self,
        viewer: Viewer,
        group_id: Uuid,
        filter: &TaskFilter,
        field_filter: Option<RequestedFieldFilter>,
        order: TaskOrder,
        page: SortedPageRequest,
    ) -> AppResult<Vec<Task>> {
        let group = self.ensure_group_visible(viewer, group_id).await?;
        let include_manager_fields =
            crate::access::enforce::include_manager_fields(&self.db, viewer, group.workspace_id)
                .await?;
        let mut filter = filter.clone();
        if let Some(requested) = field_filter {
            filter.field = Some(
                super::listing_fields::resolve_field_filter(
                    &self.db,
                    group_id,
                    include_manager_fields,
                    requested,
                )
                .await?,
            );
        }
        if let Some(field_id) = order.field_id {
            super::listing_fields::ensure_sortable_field(
                &self.db,
                group_id,
                include_manager_fields,
                field_id,
            )
            .await?;
        }
        let scope = ListScope {
            group_id: Some(group_id),
            user_id: viewer.user_id,
            sees_all: viewer.sees_all,
            include_manager_fields,
        };
        Ok(listing::list(&self.db, scope, &filter, order, page).await?)
    }
    /// `all_levels`, in manual order unless sorted otherwise. `404` if the
    pub async fn subtasks(
        &self,
        viewer: Viewer,
        id: Uuid,
        all_levels: bool,
        archived: bool,
        order: TaskOrder,
        page: SortedPageRequest,
    ) -> AppResult<Vec<Task>> {
        let parent = self.get(viewer, id).await?;
        let filter = TaskFilter {
            parent: if all_levels {
                ParentFilter::DescendantsOf(parent.id)
            } else {
                ParentFilter::Of(parent.id)
            },
            archived,
            ..TaskFilter::all()
        };
        self.list(viewer, parent.group_id, &filter, None, order, page)
            .await
    }
    /// groups of active workspaces only, admins included).
    pub async fn mine(
        &self,
        viewer: Viewer,
        filter: &TaskFilter,
        order: TaskOrder,
        page: SortedPageRequest,
    ) -> AppResult<Vec<Task>> {
        let scope = ListScope {
            group_id: None,
            user_id: viewer.user_id,
            sees_all: false,
            include_manager_fields: true,
        };
        let filter = TaskFilter {
            assignee_id: Some(viewer.user_id),
            ..filter.clone()
        };
        let mut rows = listing::list(&self.db, scope, &filter, order, page).await?;
        self.filter_hidden_fields(viewer, &mut rows).await?;
        Ok(rows)
    }
    /// `404` if the workspace or the task is not visible, or the key is not
    pub async fn find_by_key(
        &self,
        viewer: Viewer,
        workspace_id: Uuid,
        key: &str,
    ) -> AppResult<Task> {
        workspaces::repository::find_visible(
            &self.db,
            workspace_id,
            viewer.user_id,
            viewer.sees_all,
        )
        .await?
        .ok_or(AppError::NotFound)?;
        let (group_key, number) = parse_task_key(key).ok_or(AppError::NotFound)?;
        let id = repository::find_by_key(&self.db, workspace_id, group_key.as_str(), number)
            .await?
            .ok_or(AppError::NotFound)?;
        self.get(viewer, id).await
    }

    pub(super) async fn ensure_group_visible(
        &self,
        viewer: Viewer,
        group_id: Uuid,
    ) -> AppResult<groups::model::Group> {
        groups::repository::find_visible(&self.db, group_id, viewer.user_id, viewer.sees_all)
            .await?
            .ok_or(AppError::NotFound)
    }

    pub(in crate::tasks) async fn filter_hidden_fields(
        &self,
        viewer: Viewer,
        tasks: &mut [Task],
    ) -> AppResult<()> {
        use std::collections::{HashMap, HashSet};
        if tasks.is_empty() || viewer.is_system() || viewer.role == crate::users::model::Role::Admin
        {
            return Ok(());
        }
        let mut by_workspace: HashMap<Uuid, bool> = HashMap::new();
        for task in tasks.iter() {
            by_workspace.entry(task.workspace_id).or_insert(false);
        }
        for (workspace_id, include) in by_workspace.iter_mut() {
            *include =
                crate::access::enforce::include_manager_fields(&self.db, viewer, *workspace_id)
                    .await?;
        }
        let hidden_workspaces: HashSet<Uuid> = by_workspace
            .into_iter()
            .filter_map(|(id, include)| (!include).then_some(id))
            .collect();
        if hidden_workspaces.is_empty() {
            return Ok(());
        }
        let mut hidden_by_workspace: HashMap<Uuid, HashSet<Uuid>> = HashMap::new();
        for workspace_id in hidden_workspaces {
            let ids =
                crate::access::repository::visible_field_ids(&self.db, workspace_id, false).await?;
            let visible: HashSet<Uuid> = ids.into_iter().collect();
            hidden_by_workspace.insert(workspace_id, visible);
        }
        for task in tasks.iter_mut() {
            if let Some(visible) = hidden_by_workspace.get(&task.workspace_id) {
                task.fields
                    .0
                    .retain(|field| visible.contains(&field.field_id));
            }
        }
        Ok(())
    }
}
