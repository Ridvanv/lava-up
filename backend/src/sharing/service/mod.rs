mod manage;
mod manage_helpers;
mod revoke;
mod view;
mod view_support;
mod visibility;

use std::{sync::Arc, time::Duration};

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    access::service::AccessService,
    docs::DocService,
    groups::GroupService,
    infra::{cache::Cache, rate_limit::RateLimiter},
    sharing::model::{Share, ShareResourceType},
    sprints::SprintService,
    tasks::TaskService,
    workspaces::WorkspaceService,
};

const CACHE_MODULE: &str = "shares";
const CACHE_TTL: Duration = Duration::from_secs(300);

#[derive(Clone)]
pub struct ShareService {
    pub(super) db: PgPool,
    pub(super) access: AccessService,
    cache: Cache,
    rate_limiter: Arc<dyn RateLimiter>,
    pub(super) workspaces: WorkspaceService,
    pub(super) groups: GroupService,
    pub(super) tasks: TaskService,
    pub(super) docs: DocService,
    pub(super) sprints: SprintService,
}

impl ShareService {
    #[allow(
        clippy::too_many_arguments,
        reason = "explicit composition-root wiring"
    )]
    pub fn new(
        db: PgPool,
        access: AccessService,
        cache: Cache,
        rate_limiter: Arc<dyn RateLimiter>,
        workspaces: WorkspaceService,
        groups: GroupService,
        tasks: TaskService,
        docs: DocService,
        sprints: SprintService,
    ) -> Self {
        Self {
            db,
            access,
            cache,
            rate_limiter,
            workspaces,
            groups,
            tasks,
            docs,
            sprints,
        }
    }

    /// Public links are looked up by token hash only; the raw token never
    /// leaves the creation response.
    pub(super) fn link_key(&self, token_hash: &[u8]) -> String {
        self.cache
            .key(CACHE_MODULE, &URL_SAFE_NO_PAD.encode(token_hash))
    }

    /// Grants are looked up by the grantee and the exact resource they were
    /// given, never by email.
    pub(super) fn grant_key(
        &self,
        grantee_id: Uuid,
        resource_type: ShareResourceType,
        resource_id: Uuid,
    ) -> String {
        self.cache.key(
            CACHE_MODULE,
            &format!("{grantee_id}:{}:{resource_id}", resource_type.as_str()),
        )
    }

    pub(super) async fn cache_share(&self, key: &str, share: &Share) {
        self.cache
            .set(key, &super::model::CachedShare::from(share), CACHE_TTL)
            .await;
    }

    /// Called after the revocation commits. The next request is a cache miss
    /// and reads `revoked_at` from Postgres.
    pub(super) async fn forget(&self, share: &Share) {
        let key = match (share.kind, share.token_hash.as_deref(), share.grantee_id) {
            (super::model::ShareKind::Link, Some(hash), _) => self.link_key(hash),
            (super::model::ShareKind::Grant, _, Some(grantee_id)) => {
                self.grant_key(grantee_id, share.resource_type, share.resource_id)
            }
            _ => return,
        };
        self.cache.delete(&[key]).await;
    }
}
