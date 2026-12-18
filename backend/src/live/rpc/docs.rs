//! Read-side unary calls for co-editing: subscribe and state-vector
//! sync. They share `LiveService`, auth and the router with `Watch`.

use axum::http::Method;
use connectrpc::{ConnectError, RequestContext, Response, ServiceRequest};
use uuid::Uuid;

use crate::{
    auth::session::{AuthSession, Checks, resolve},
    error::AppError,
    lavaup::live::v1::{
        DocSubscribeRequest, DocSubscribeResponse, DocSyncRequest, DocSyncResponse,
    },
    live::rpc::{connect_error, service::LiveServiceImpl},
    workspaces::model::Viewer,
};

impl LiveServiceImpl {
    pub(super) async fn rpc_doc_subscribe(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, DocSubscribeRequest>,
    ) -> Result<Response<DocSubscribeResponse>, ConnectError> {
        let session = self.caller(ctx).await?;
        let target = self.target(&session, request.page_id, request.connection_id)?;
        let subscribed = self
            .docs
            .subscribe(target.viewer, target.page_id, target.connection_id)
            .await
            .map_err(connect_error)?;
        Ok(Response::new(DocSubscribeResponse {
            sequence: subscribed.sequence as u64,
            state_vector: subscribed.state_vector,
            ..Default::default()
        }))
    }

    pub(super) async fn rpc_doc_sync(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, DocSyncRequest>,
    ) -> Result<Response<DocSyncResponse>, ConnectError> {
        let session = self.caller(ctx).await?;
        let target = self.target(&session, request.page_id, request.connection_id)?;
        let synced = self
            .docs
            .sync(
                target.viewer,
                target.page_id,
                target.connection_id,
                request.state_vector,
            )
            .await
            .map_err(connect_error)?;
        Ok(Response::new(DocSyncResponse {
            sequence: synced.sequence as u64,
            update: synced.update,
            state_vector: synced.state_vector,
            ..Default::default()
        }))
    }

    /// Unary calls change server state, so cookie callers need a CSRF token as
    /// well as a matching Origin. Bearer callers are unchanged.
    pub(super) async fn caller(&self, ctx: RequestContext) -> Result<AuthSession, ConnectError> {
        resolve(
            ctx.headers(),
            &Method::POST,
            &self.auth,
            &self.config,
            Checks {
                csrf: true,
                origin: true,
            },
        )
        .await
        .map_err(connect_error)
    }

    pub(super) fn target(
        &self,
        session: &AuthSession,
        page: &str,
        connection: &str,
    ) -> Result<Target, ConnectError> {
        Ok(Target {
            viewer: Viewer::of(session),
            page_id: self.parse_id(page, "page id")?,
            connection_id: self.parse_id(connection, "connection id")?,
        })
    }

    pub(super) fn parse_id(&self, value: &str, field: &'static str) -> Result<Uuid, ConnectError> {
        Uuid::parse_str(value)
            .map_err(|_| connect_error(AppError::BadRequest(format!("invalid {field}"))))
    }
}

/// The caller, page and editor connection of one unary request.
pub(super) struct Target {
    pub(super) viewer: Viewer,
    pub(super) page_id: Uuid,
    pub(super) connection_id: Uuid,
}
