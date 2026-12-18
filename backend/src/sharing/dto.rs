//! HTTP request and response bodies for public links and account grants.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use time::{Duration, OffsetDateTime, format_description::well_known::Rfc3339};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::model::{ShareKind, ShareListing, ShareResourceType, ShareScope};
use crate::{
    error::{AppError, AppResult},
    infra::token::MAX_TOKEN_LEN,
    users::values::Email,
    validation::Validator,
};

const MAX_EXPIRY: Duration = Duration::days(365);

/// A validated share creation command, shared by links and grants.
#[derive(Debug, Clone, Copy)]
pub(super) struct CreateShare {
    pub resource_type: ShareResourceType,
    pub resource_id: Uuid,
    pub expires_at: Option<OffsetDateTime>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[schema(as = CreateShareLinkRequest)]
pub struct CreateLinkRequest {
    pub resource_type: ShareResourceType,
    pub resource_id: Uuid,
    #[serde(default)]
    pub expires_at: Option<String>,
}

impl CreateLinkRequest {
    pub(super) fn parse(&self) -> AppResult<CreateShare> {
        let mut validator = Validator::default();
        let expires_at = validator
            .check("expires_at", parse_expiry(self.expires_at.as_deref()))
            .flatten();
        if validator.has_errors() {
            return Err(validator.into_error());
        }
        Ok(CreateShare {
            resource_type: self.resource_type,
            resource_id: self.resource_id,
            expires_at,
        })
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateGrantRequest {
    pub resource_type: ShareResourceType,
    pub resource_id: Uuid,
    pub grantee_email: String,
    #[serde(default)]
    pub expires_at: Option<String>,
}

impl CreateGrantRequest {
    pub(super) fn parse(&self) -> AppResult<(CreateShare, Email)> {
        let mut validator = Validator::default();
        let expires_at = validator
            .check("expires_at", parse_expiry(self.expires_at.as_deref()))
            .flatten();
        let email = validator.check("grantee_email", Email::parse(&self.grantee_email));
        if validator.has_errors() {
            return Err(validator.into_error());
        }
        let Some(email) = email else {
            return Err(validator.into_error());
        };
        Ok((
            CreateShare {
                resource_type: self.resource_type,
                resource_id: self.resource_id,
                expires_at,
            },
            email,
        ))
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PublicViewRequest {
    pub token: String,
    pub resource_type: ShareResourceType,
    pub resource_id: Uuid,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct GrantedViewRequest {
    pub resource_type: ShareResourceType,
    pub resource_id: Uuid,
}

#[derive(Debug, Deserialize, IntoParams, ToSchema)]
#[into_params(parameter_in = Query)]
pub struct ListSharesQuery {
    pub resource_type: ShareResourceType,
    pub resource_id: Uuid,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LinkCreatedResponse {
    pub id: Uuid,
    /// The complete token. Returned only here; only its hash is stored.
    pub token: String,
    pub resource_type: ShareResourceType,
    pub resource_id: Uuid,
    pub scope: ShareScope,
    #[serde(with = "time::serde::rfc3339::option")]
    pub expires_at: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ShareResponse {
    pub id: Uuid,
    pub kind: ShareKind,
    pub resource_type: ShareResourceType,
    pub resource_id: Uuid,
    pub scope: ShareScope,
    pub grantee_id: Option<Uuid>,
    pub grantee_email: Option<String>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub expires_at: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub revoked_at: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339::option")]
    pub last_used_at: Option<OffsetDateTime>,
}

impl From<ShareListing> for ShareResponse {
    fn from(listing: ShareListing) -> Self {
        let share = listing.share;
        Self {
            id: share.id,
            kind: share.kind,
            resource_type: share.resource_type,
            resource_id: share.resource_id,
            scope: share.scope,
            grantee_id: share.grantee_id,
            grantee_email: listing.grantee_email,
            expires_at: share.expires_at,
            revoked_at: share.revoked_at,
            created_at: share.created_at,
            last_used_at: share.last_used_at,
        }
    }
}

/// A shared doc's or page's `resource`: the doc and its live pages with their bodies, parents first
/// in tree order (`parent_page_id` and `position` rebuild the tree). For a shared page, `pages`
/// holds only that page (first) and its subpages.
#[derive(Serialize, ToSchema)]
pub struct SharedDocResponse {
    pub doc: crate::docs::dto::DocResponse,
    pub pages: Vec<crate::docs::dto::PageResponse>,
}

/// What a shared sprint shows: the sprint, where it lives, its list's statuses (board order) and its
/// tasks, subtasks included (`parent_task_id` nests them under their parent).
#[derive(Serialize, ToSchema)]
pub struct SharedSprintResponse {
    pub sprint: crate::sprints::dto::SprintResponse,
    /// The sprint's list (group).
    pub group_name: String,
    /// The space (workspace) the list belongs to.
    pub workspace_name: String,
    pub statuses: Vec<crate::statuses::dto::StatusResponse>,
    pub tasks: Vec<crate::tasks::dto::TaskResponse>,
}

/// A read-only projection of exactly one shared resource.
#[derive(Debug, Serialize, ToSchema)]
pub struct SharedResourceResponse {
    pub resource_type: ShareResourceType,
    pub resource_id: Uuid,
    pub scope: ShareScope,
    pub title: String,
    /// The matching resource response from its own module's API; for a doc, a
    /// `SharedDocResponse` (the doc with its pages); for a doc page, the same with only that page
    /// and its subpages; for a sprint, a `SharedSprintResponse`.
    pub resource: Value,
}

fn parse_expiry(raw: Option<&str>) -> Result<Option<OffsetDateTime>, String> {
    let Some(raw) = raw else {
        return Ok(None);
    };
    let raw = raw.trim();
    if raw.is_empty() {
        return Ok(None);
    }
    let parsed = OffsetDateTime::parse(raw, &Rfc3339)
        .map_err(|_| "must be an RFC 3339 timestamp".to_owned())?;
    let now = OffsetDateTime::now_utc();
    if parsed <= now {
        return Err("must be in the future".into());
    }
    if parsed > now + MAX_EXPIRY {
        return Err("must be no more than 365 days in the future".into());
    }
    Ok(Some(parsed))
}

/// A token is only a lookup key; malformed or oversized values fail alike.
pub(super) fn parse_token(raw: &str) -> AppResult<String> {
    let token = raw.trim();
    if token.is_empty() || token.len() > MAX_TOKEN_LEN || token.chars().any(char::is_control) {
        return Err(AppError::InvalidToken);
    }
    Ok(token.to_owned())
}
