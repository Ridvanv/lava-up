//! Read-only resolution of public links and account grants.
//!
//! Cache entries only hold share metadata. The requested resource must match
//! the share exactly, and Postgres rechecks that the resource and its ancestors
//! are live on every view. Scope is `view`; there is no write path here.

use uuid::Uuid;

use crate::{
    auth::AuthSession,
    docs::{dto::DocResponse, dto::PageResponse, repository as docs_repository},
    error::{AppError, AppResult},
    groups::{dto::GroupResponse, repository as groups_repository},
    http::extract::ClientInfo,
    infra::{
        rate_limit::{enforce, policy},
        token,
    },
    pagination::SortedPageRequest,
    sharing::{
        dto::{
            GrantedViewRequest, PublicViewRequest, SharedDocResponse, SharedResourceResponse,
            SharedSprintResponse, parse_token,
        },
        model::{CachedShare, ShareResourceType, ShareScope},
        repository,
    },
    sprints::{dto::SprintResponse, repository as sprints_repository},
    statuses::{dto::StatusResponse, repository as statuses_repository},
    tasks::{
        dto::TaskResponse,
        filter::{ParentFilter, SprintFilter, TaskFilter},
        order::{TaskOrder, TaskSort},
        repository as tasks_repository,
        repository::listing::{self as tasks_listing, ListScope},
    },
    workspaces::{dto::WorkspaceResponse, repository as workspaces_repository},
};

use super::{CACHE_TTL, ShareService};

/// Pages a shared doc shows at most (its whole tree, for any doc of a sensible size).
const SHARED_DOC_PAGES: i64 = 500;

/// Tasks (subtasks included) a shared sprint shows at most.
const SHARED_SPRINT_TASKS: i64 = 500;

impl ShareService {
    pub async fn view_public(
        &self,
        request: &PublicViewRequest,
        client: &ClientInfo,
    ) -> AppResult<SharedResourceResponse> {
        enforce(
            &*self.rate_limiter,
            "share_public",
            &client.rate_limit_key(),
            policy::SHARE_VIEW_PER_CLIENT,
        )
        .await?;
        let token = parse_token(&request.token)?;
        let hash = token::hash(&token);
        let key = self.link_key(&hash);
        let share = self
            .cache
            .get_or_load::<CachedShare, sqlx::Error, _, _>(&key, CACHE_TTL, || async {
                Ok(repository::find_active_link(&self.db, &hash)
                    .await?
                    .map(|share| CachedShare::from(&share)))
            })
            .await?
            .ok_or(AppError::InvalidToken)?;
        require_match(
            &share,
            request.resource_type,
            request.resource_id,
            AppError::InvalidToken,
        )?;
        self.finish_view(share, AppError::InvalidToken).await
    }

    pub async fn view_granted(
        &self,
        session: &AuthSession,
        request: &GrantedViewRequest,
        client: &ClientInfo,
    ) -> AppResult<SharedResourceResponse> {
        enforce(
            &*self.rate_limiter,
            "share_grant",
            &client.rate_limit_key(),
            policy::SHARE_VIEW_PER_CLIENT,
        )
        .await?;
        let grantee_id = session.user.id;
        let key = self.grant_key(grantee_id, request.resource_type, request.resource_id);
        let share = self
            .cache
            .get_or_load::<CachedShare, sqlx::Error, _, _>(&key, CACHE_TTL, || async {
                Ok(repository::find_active_grant(
                    &self.db,
                    grantee_id,
                    request.resource_type,
                    request.resource_id,
                )
                .await?
                .map(|share| CachedShare::from(&share)))
            })
            .await?
            .ok_or(AppError::NotFound)?;
        require_match(
            &share,
            request.resource_type,
            request.resource_id,
            AppError::NotFound,
        )?;
        self.finish_view(share, AppError::NotFound).await
    }

    async fn finish_view(
        &self,
        share: CachedShare,
        not_allowed: AppError,
    ) -> AppResult<SharedResourceResponse> {
        if share.scope != ShareScope::View {
            return Err(not_allowed);
        }
        if !repository::is_active(&self.db, share.id).await? {
            return Err(not_allowed);
        }
        if !repository::resource_is_live(&self.db, share.resource_type, share.resource_id).await? {
            return Err(not_allowed);
        }
        let response = self.project(share.resource_type, share.resource_id).await?;
        repository::mark_used(&self.db, share.id).await?;
        Ok(response)
    }

    async fn project(
        &self,
        resource_type: ShareResourceType,
        id: Uuid,
    ) -> AppResult<SharedResourceResponse> {
        let (title, resource) = match resource_type {
            ShareResourceType::Workspace => {
                let w = workspaces_repository::find(&self.db, id)
                    .await?
                    .ok_or(AppError::NotFound)?;
                (w.name.clone(), to_value(WorkspaceResponse::from(w))?)
            }
            ShareResourceType::Group => {
                let g = groups_repository::find(&self.db, id)
                    .await
                    .map_err(|e| match e {
                        sqlx::Error::RowNotFound => AppError::NotFound,
                        e => e.into(),
                    })?;
                (g.name.clone(), to_value(GroupResponse::from(g))?)
            }
            ShareResourceType::Task => {
                let mut task = tasks_repository::find(&self.db, id)
                    .await?
                    .ok_or(AppError::NotFound)?;
                let vis: std::collections::HashSet<Uuid> =
                    crate::access::repository::visible_field_ids(
                        &self.db,
                        task.workspace_id,
                        false,
                    )
                    .await?
                    .into_iter()
                    .collect();
                task.fields.0.retain(|f| vis.contains(&f.field_id));
                (task.title.clone(), to_value(TaskResponse::from(task))?)
            }
            ShareResourceType::Doc => {
                let d = docs_repository::docs::find(&self.db, id)
                    .await?
                    .ok_or(AppError::NotFound)?;
                let pages = docs_repository::pages::live_tree(&self.db, id, SHARED_DOC_PAGES)
                    .await?
                    .into_iter()
                    .map(PageResponse::from)
                    .collect();
                (
                    d.name.clone(),
                    to_value(SharedDocResponse {
                        doc: DocResponse::from(d),
                        pages,
                    })?,
                )
            }
            ShareResourceType::DocPage => {
                // The shared page and its subpages, the page first; never its siblings or parents.
                let pages =
                    docs_repository::pages::live_subtree(&self.db, id, SHARED_DOC_PAGES).await?;
                let page = pages.first().ok_or(AppError::NotFound)?;
                let title = page.title.clone();
                let d = docs_repository::docs::find(&self.db, page.doc_id)
                    .await?
                    .ok_or(AppError::NotFound)?;
                (
                    title,
                    to_value(SharedDocResponse {
                        doc: DocResponse::from(d),
                        pages: pages.into_iter().map(PageResponse::from).collect(),
                    })?,
                )
            }
            ShareResourceType::Sprint => {
                let shared = self.shared_sprint(id).await?;
                (shared.sprint.name.clone(), to_value(shared)?)
            }
        };
        Ok(SharedResourceResponse {
            resource_type,
            resource_id: id,
            scope: ShareScope::View,
            title,
            resource,
        })
    }
}

impl ShareService {
    /// The sprint with its tasks, read membership-free: the share was checked and the sprint is live.
    /// Manager-only custom fields are dropped, as for a shared task.
    async fn shared_sprint(&self, id: Uuid) -> AppResult<SharedSprintResponse> {
        let sprint = sprints_repository::find(&self.db, id)
            .await?
            .ok_or(AppError::NotFound)?;
        let group = groups_repository::find(&self.db, sprint.group_id)
            .await
            .map_err(|e| match e {
                sqlx::Error::RowNotFound => AppError::NotFound,
                e => e.into(),
            })?;
        let workspace = workspaces_repository::find(&self.db, group.workspace_id)
            .await?
            .ok_or(AppError::NotFound)?;
        let statuses = statuses_repository::list(&self.db, group.id, false).await?;
        let scope = ListScope {
            group_id: Some(group.id),
            // Membership-free: the share already decided who may read.
            user_id: Uuid::nil(),
            sees_all: true,
            include_manager_fields: false,
        };
        let filter = TaskFilter {
            parent: ParentFilter::Any,
            sprint: SprintFilter::Of(id),
            ..TaskFilter::all()
        };
        let order = TaskOrder::by(TaskSort::Position);
        let page = SortedPageRequest {
            limit: SHARED_SPRINT_TASKS,
            sort_tag: order.tag(),
            after: None,
        };
        let mut tasks = tasks_listing::list(&self.db, scope, &filter, order, page).await?;
        tasks.truncate(usize::try_from(SHARED_SPRINT_TASKS).unwrap_or(usize::MAX));
        let visible: std::collections::HashSet<Uuid> =
            crate::access::repository::visible_field_ids(&self.db, workspace.id, false)
                .await?
                .into_iter()
                .collect();
        for task in &mut tasks {
            task.fields.0.retain(|f| visible.contains(&f.field_id));
        }
        Ok(SharedSprintResponse {
            sprint: SprintResponse::from(sprint),
            group_name: group.name,
            workspace_name: workspace.name,
            statuses: statuses.into_iter().map(StatusResponse::from).collect(),
            tasks: tasks.into_iter().map(TaskResponse::from).collect(),
        })
    }
}

fn require_match(s: &CachedShare, rt: ShareResourceType, id: Uuid, err: AppError) -> AppResult<()> {
    if s.resource_type == rt && s.resource_id == id {
        Ok(())
    } else {
        Err(err)
    }
}

fn to_value<T: serde::Serialize>(v: T) -> AppResult<serde_json::Value> {
    serde_json::to_value(v).map_err(|e| AppError::Internal(e.into()))
}
