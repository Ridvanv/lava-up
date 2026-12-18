//! `LiveService` implementation: the Connect router's single service.
//!
//! `Watch` is the read stream; the unary doc methods are the co-editing write
//! path. Both use the same auth resolver, envelope and in-process hub.

use std::sync::Arc;

use connectrpc::{Encodable, RequestContext, ServiceRequest, ServiceResult, ServiceStream};

use crate::{
    auth::service::AuthService,
    config::Config,
    docs::realtime::DocRealtimeService,
    groups::GroupService,
    lavaup::live::v1::{
        DocAwarenessRequest, DocAwarenessResponse, DocSaveVersionRequest, DocSaveVersionResponse,
        DocSubscribeRequest, DocSubscribeResponse, DocSyncRequest, DocSyncResponse,
        DocUnsubscribeRequest, DocUnsubscribeResponse, DocUpdateRequest, DocUpdateResponse,
        LiveService, TaskFieldPresenceRequest, TaskFieldPresenceResponse, TaskViewPresenceRequest,
        TaskViewPresenceResponse, UpdateTaskFieldValueRequest, UpdateTaskFieldValueResponse,
        WatchRequest, WatchResponse,
    },
    live::{hub::EventHub, service::NotificationService},
    tasks::{TaskService, fields::FieldService},
};

/// Connect implementation of the generated service trait. Fields are shared
/// with the sibling method modules through `pub(super)`.
pub struct LiveServiceImpl {
    pub(super) notifications: NotificationService,
    pub(super) hub: EventHub,
    pub(super) auth: AuthService,
    pub(super) config: Arc<Config>,
    pub(super) docs: DocRealtimeService,
    pub(super) fields: FieldService,
    pub(super) tasks: TaskService,
    pub(super) groups: GroupService,
}

impl LiveServiceImpl {
    #[allow(
        clippy::too_many_arguments,
        reason = "one argument per stored column or request part"
    )]
    pub fn new(
        notifications: NotificationService,
        hub: EventHub,
        auth: AuthService,
        config: Arc<Config>,
        docs: DocRealtimeService,
        fields: FieldService,
        tasks: TaskService,
        groups: GroupService,
    ) -> Self {
        Self {
            notifications,
            hub,
            auth,
            config,
            docs,
            fields,
            tasks,
            groups,
        }
    }
}

impl LiveService for LiveServiceImpl {
    async fn watch(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, WatchRequest>,
    ) -> ServiceResult<ServiceStream<impl Encodable<WatchResponse> + Send + use<>>> {
        self.rpc_watch(ctx, request).await
    }

    async fn doc_subscribe<'a>(
        &'a self,
        ctx: RequestContext,
        request: ServiceRequest<'_, DocSubscribeRequest>,
    ) -> ServiceResult<impl Encodable<DocSubscribeResponse> + Send + use<'a>> {
        self.rpc_doc_subscribe(ctx, request).await
    }

    async fn doc_sync<'a>(
        &'a self,
        ctx: RequestContext,
        request: ServiceRequest<'_, DocSyncRequest>,
    ) -> ServiceResult<impl Encodable<DocSyncResponse> + Send + use<'a>> {
        self.rpc_doc_sync(ctx, request).await
    }

    async fn doc_update<'a>(
        &'a self,
        ctx: RequestContext,
        request: ServiceRequest<'_, DocUpdateRequest>,
    ) -> ServiceResult<impl Encodable<DocUpdateResponse> + Send + use<'a>> {
        self.rpc_doc_update(ctx, request).await
    }

    async fn doc_awareness<'a>(
        &'a self,
        ctx: RequestContext,
        request: ServiceRequest<'_, DocAwarenessRequest>,
    ) -> ServiceResult<impl Encodable<DocAwarenessResponse> + Send + use<'a>> {
        self.rpc_doc_awareness(ctx, request).await
    }

    async fn doc_unsubscribe<'a>(
        &'a self,
        ctx: RequestContext,
        request: ServiceRequest<'_, DocUnsubscribeRequest>,
    ) -> ServiceResult<impl Encodable<DocUnsubscribeResponse> + Send + use<'a>> {
        self.rpc_doc_unsubscribe(ctx, request).await
    }

    async fn doc_save_version<'a>(
        &'a self,
        ctx: RequestContext,
        request: ServiceRequest<'_, DocSaveVersionRequest>,
    ) -> ServiceResult<impl Encodable<DocSaveVersionResponse> + Send + use<'a>> {
        self.rpc_doc_save_version(ctx, request).await
    }

    async fn report_task_view_presence<'a>(
        &'a self,
        ctx: RequestContext,
        request: ServiceRequest<'_, TaskViewPresenceRequest>,
    ) -> ServiceResult<impl Encodable<TaskViewPresenceResponse> + Send + use<'a>> {
        self.rpc_report_task_view_presence(ctx, request).await
    }

    async fn report_task_field_presence<'a>(
        &'a self,
        ctx: RequestContext,
        request: ServiceRequest<'_, TaskFieldPresenceRequest>,
    ) -> ServiceResult<impl Encodable<TaskFieldPresenceResponse> + Send + use<'a>> {
        self.rpc_report_task_field_presence(ctx, request).await
    }

    async fn update_task_field_value<'a>(
        &'a self,
        ctx: RequestContext,
        request: ServiceRequest<'_, UpdateTaskFieldValueRequest>,
    ) -> ServiceResult<impl Encodable<UpdateTaskFieldValueResponse> + Send + use<'a>> {
        self.rpc_update_task_field_value(ctx, request).await
    }
}
