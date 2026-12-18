//! HTTP handlers for the audit log.

use axum::{Json, extract::State};

use super::{
    AuditService,
    dto::{AuditEventResponse, ListAuditEventsQuery},
};
use crate::{
    auth::{Authorized, require::ViewAudit},
    error::AppResult,
    http::{extract::ApiQuery, paths},
    pagination::Paginated,
};

/// List audit events, newest first. Requires `audit.view`.
#[utoipa::path(
    get, path = paths::audit::COLLECTION, tag = "audit",
    params(ListAuditEventsQuery),
    responses(
        (status = 200, body = Paginated<AuditEventResponse>),
        (status = 401), (status = 403), (status = 422),
    )
)]
pub async fn list(
    State(audit): State<AuditService>,
    _caller: Authorized<ViewAudit>,
    ApiQuery(query): ApiQuery<ListAuditEventsQuery>,
) -> AppResult<Json<Paginated<AuditEventResponse>>> {
    let (filter, page) = query.into_parts()?;
    let events = audit.list(&filter, page).await?;
    Ok(Json(Paginated::from_rows(events, page, |event| event.id)))
}
