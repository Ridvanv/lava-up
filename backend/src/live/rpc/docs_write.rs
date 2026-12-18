//! Write-side unary calls for co-editing: validated updates, ephemeral
//! awareness, unsubscribe and an explicit save-version request.

use connectrpc::{ConnectError, RequestContext, Response, ServiceRequest};

use crate::{
    docs::realtime::AwarenessState,
    lavaup::live::v1::{
        DocAwarenessRequest, DocAwarenessResponse, DocSaveVersionRequest, DocSaveVersionResponse,
        DocUnsubscribeRequest, DocUnsubscribeResponse, DocUpdateRequest, DocUpdateResponse,
    },
    live::rpc::{connect_error, service::LiveServiceImpl},
    workspaces::model::Viewer,
};

impl LiveServiceImpl {
    pub(super) async fn rpc_doc_update(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, DocUpdateRequest>,
    ) -> Result<Response<DocUpdateResponse>, ConnectError> {
        let session = self.caller(ctx).await?;
        let target = self.target(&session, request.page_id, request.connection_id)?;
        let sequence = self
            .docs
            .update(
                target.viewer,
                target.page_id,
                target.connection_id,
                request.update,
            )
            .await
            .map_err(connect_error)?;
        Ok(Response::new(DocUpdateResponse {
            sequence: sequence as u64,
            ..Default::default()
        }))
    }

    pub(super) async fn rpc_doc_awareness(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, DocAwarenessRequest>,
    ) -> Result<Response<DocAwarenessResponse>, ConnectError> {
        let session = self.caller(ctx).await?;
        let target = self.target(&session, request.page_id, request.connection_id)?;
        self.docs
            .awareness(
                target.viewer,
                target.page_id,
                target.connection_id,
                AwarenessState {
                    cursor: request.cursor,
                    selection: request.selection,
                    user_name: request.user_name,
                    color: request.color,
                },
            )
            .await
            .map_err(connect_error)?;
        Ok(Response::new(DocAwarenessResponse::default()))
    }

    pub(super) async fn rpc_doc_unsubscribe(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, DocUnsubscribeRequest>,
    ) -> Result<Response<DocUnsubscribeResponse>, ConnectError> {
        let session = self.caller(ctx).await?;
        let target = self.target(&session, request.page_id, request.connection_id)?;
        self.docs
            .unsubscribe(target.viewer.user_id, target.page_id, target.connection_id)
            .await
            .map_err(connect_error)?;
        Ok(Response::new(DocUnsubscribeResponse::default()))
    }

    pub(super) async fn rpc_doc_save_version(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, DocSaveVersionRequest>,
    ) -> Result<Response<DocSaveVersionResponse>, ConnectError> {
        let session = self.caller(ctx).await?;
        let viewer = Viewer::of(&session);
        let page_id = self.parse_id(request.page_id, "page id")?;
        let version = self
            .docs
            .save_version(viewer, page_id)
            .await
            .map_err(connect_error)?;
        Ok(Response::new(DocSaveVersionResponse {
            version,
            ..Default::default()
        }))
    }
}
