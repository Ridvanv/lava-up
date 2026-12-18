use connectrpc::{ConnectError, RequestContext, Response, ServiceRequest, ServiceResult};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
use uuid::Uuid;

use crate::{
    error::AppError,
    lavaup::live::v1::{
        TaskFieldPresenceEvent, TaskFieldPresenceRequest, TaskFieldPresenceResponse,
        TaskFieldValueChangedEvent, TaskViewPresenceEvent, TaskViewPresenceRequest,
        TaskViewPresenceResponse, UpdateTaskFieldValueRequest, UpdateTaskFieldValueResponse,
    },
    live::{model::LiveEvent, repository, rpc::connect_error},
    tasks::{fields::repository::values, service::TaskEditor},
    workspaces::model::Viewer,
};

impl super::LiveServiceImpl {
    pub(super) async fn rpc_report_task_view_presence(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, TaskViewPresenceRequest>,
    ) -> ServiceResult<TaskViewPresenceResponse> {
        let session = self.caller(ctx).await?;
        let group_id = parse_id(request.group_id)?;
        let connection_id = parse_id(request.connection_id)?;
        let group = self
            .groups
            .get(Viewer::of(&session), group_id)
            .await
            .map_err(connect_error)?;
        let recipients = repository::group_recipients(self.notifications.db(), group_id)
            .await
            .map_err(|e| connect_error(e.into()))?;
        self.hub
            .publish(LiveEvent {
                id: Uuid::now_v7(),
                occurred_at: OffsetDateTime::now_utc(),
                recipients,
                cursor: None,
                payload: crate::lavaup::live::v1::__buffa::oneof::event_envelope::Payload::TaskViewPresence(
                    Box::new(TaskViewPresenceEvent {
                        group_id: group_id.to_string(),
                        workspace_id: group.workspace_id.to_string(),
                        user_id: session.user.id.to_string(),
                        user_name: request.user_name.to_string(),
                        color: request.color.to_string(),
                        view: request.view.to_string(),
                        task_id: request.task_id.map(|s| s.to_string()),
                        field_id: request.field_id.map(|s| s.to_string()),
                        connection_id: connection_id.to_string(),
                        ..Default::default()
                    }),
                ),
            })
            .await;
        Ok(Response::new(TaskViewPresenceResponse::default()))
    }

    pub(super) async fn rpc_report_task_field_presence(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, TaskFieldPresenceRequest>,
    ) -> ServiceResult<TaskFieldPresenceResponse> {
        let session = self.caller(ctx).await?;
        let task_id = parse_id(request.task_id)?;
        let field_id = parse_id(request.field_id)?;
        let connection_id = parse_id(request.connection_id)?;
        let task = self
            .tasks
            .get(Viewer::of(&session), task_id)
            .await
            .map_err(connect_error)?;
        let recipients = repository::task_recipients(self.notifications.db(), task_id)
            .await
            .map_err(|e| connect_error(e.into()))?;
        self.hub
            .publish(LiveEvent {
                id: Uuid::now_v7(),
                occurred_at: OffsetDateTime::now_utc(),
                recipients,
                cursor: None,
                payload: crate::lavaup::live::v1::__buffa::oneof::event_envelope::Payload::TaskFieldPresence(
                    Box::new(TaskFieldPresenceEvent {
                        task_id: task_id.to_string(),
                        field_id: field_id.to_string(),
                        workspace_id: task.workspace_id.to_string(),
                        group_id: task.group_id.to_string(),
                        user_id: session.user.id.to_string(),
                        user_name: request.user_name.to_string(),
                        color: request.color.to_string(),
                        cursor: request.cursor.to_vec(),
                        connection_id: connection_id.to_string(),
                        ..Default::default()
                    }),
                ),
            })
            .await;
        Ok(Response::new(TaskFieldPresenceResponse::default()))
    }

    pub(super) async fn rpc_update_task_field_value(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, UpdateTaskFieldValueRequest>,
    ) -> ServiceResult<UpdateTaskFieldValueResponse> {
        let session = self.caller(ctx).await?;
        let task_id = parse_id(request.task_id)?;
        let field_id = parse_id(request.field_id)?;
        let editor = TaskEditor::of(&session);
        let viewer = Viewer::of(&session);

        // conflict check
        if !request.expected_updated_at.is_empty() {
            let expected =
                OffsetDateTime::parse(request.expected_updated_at, &Rfc3339).map_err(|_| {
                    connect_error(AppError::field(
                        "expected_updated_at",
                        "must be RFC3339 UTC",
                    ))
                })?;
            let current = values::updated_at(self.notifications.db(), task_id, field_id)
                .await
                .map_err(|e| connect_error(e.into()))?;
            if current != Some(expected) {
                return Err(connect_error(AppError::Conflict(
                    "Field value changed; refresh and retry.".into(),
                )));
            }
        }

        let task = if request.clear {
            self.fields
                .clear_value(editor, task_id, field_id)
                .await
                .map_err(connect_error)?
        } else {
            let raw: serde_json::Value = serde_json::from_slice(request.value_json)
                .map_err(|_| connect_error(AppError::field("value_json", "must be valid JSON")))?;
            self.fields
                .set_value(editor, task_id, field_id, &raw)
                .await
                .map_err(connect_error)?
        };

        let updated_at = values::updated_at(self.notifications.db(), task_id, field_id)
            .await
            .map_err(|e| connect_error(e.into()))?
            .unwrap_or_else(OffsetDateTime::now_utc);
        let value_json = values::current_json(self.notifications.db(), task_id, field_id)
            .await
            .map_err(|e| connect_error(e.into()))?
            .map(|v| serde_json::to_vec(&v).unwrap_or_default())
            .unwrap_or_default();

        let recipients = repository::task_recipients(self.notifications.db(), task_id)
            .await
            .map_err(|e| connect_error(e.into()))?;
        self.hub
            .publish(LiveEvent {
                id: Uuid::now_v7(),
                occurred_at: OffsetDateTime::now_utc(),
                recipients,
                cursor: None,
                payload: crate::lavaup::live::v1::__buffa::oneof::event_envelope::Payload::TaskFieldValueChanged(
                    Box::new(TaskFieldValueChangedEvent {
                        task_id: task_id.to_string(),
                        field_id: field_id.to_string(),
                        workspace_id: task.workspace_id.to_string(),
                        group_id: task.group_id.to_string(),
                        actor_id: Some(session.user.id.to_string()),
                        value_json: value_json.clone(),
                        updated_at: updated_at.format(&Rfc3339).unwrap_or_default(),
                        cleared: request.clear,
                        ..Default::default()
                    }),
                ),
            })
            .await;

        let _ = viewer;
        Ok(Response::new(UpdateTaskFieldValueResponse {
            task_id: task_id.to_string(),
            field_id: field_id.to_string(),
            value_json,
            updated_at: updated_at.format(&Rfc3339).unwrap_or_default(),
            ..Default::default()
        }))
    }
}

fn parse_id(raw: &str) -> Result<Uuid, ConnectError> {
    Uuid::parse_str(raw).map_err(|_| connect_error(AppError::BadRequest("invalid id".into())))
}
