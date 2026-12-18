//! The one server stream. Doc page changes and awareness reuse
//! this one fan-out path; nothing here opens a socket or a second channel.

use std::time::Duration;

use axum::http::Method;
use connectrpc::{
    ConnectError, Encodable, RequestContext, Response, ServiceRequest, ServiceStream,
};
use futures::StreamExt;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    auth::session::{Checks, resolve},
    error::AppError,
    lavaup::live::v1::{
        __buffa::oneof::event_envelope::Payload, EventEnvelope, WatchRequest, WatchResponse,
    },
    live::{
        hub::Subscription,
        rpc::{connect_error, service::LiveServiceImpl},
        service::{format_rfc3339, notification_payload},
    },
};

const HEARTBEAT: Duration = Duration::from_secs(30);

impl LiveServiceImpl {
    pub(super) async fn rpc_watch(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, WatchRequest>,
    ) -> Result<Response<ServiceStream<impl Encodable<WatchResponse> + Send + use<>>>, ConnectError>
    {
        // A stream is read-only: Origin is checked, but no CSRF token is needed.
        let caller = resolve(
            ctx.headers(),
            &Method::POST,
            &self.auth,
            &self.config,
            Checks {
                csrf: false,
                origin: true,
            },
        )
        .await
        .map_err(connect_error)?;

        let cursor = parse_cursor(request.cursor)?;
        let subscription = self
            .hub
            .subscribe(caller.user.id, caller.session_id)
            .await
            .map_err(connect_error)?;
        let replay = match cursor {
            Some(cursor) => self
                .notifications
                .replay(caller.user.id, cursor)
                .await
                .map_err(connect_error)?
                .into_iter()
                .map(|notification| {
                    response(
                        notification.id,
                        notification.created_at,
                        notification_payload(&notification),
                        Some(notification.id),
                    )
                })
                .collect::<Vec<_>>(),
            None => Vec::new(),
        };

        let stream = futures::stream::iter(replay.into_iter().map(Ok)).chain(
            futures::stream::unfold(subscription, |mut subscription: Subscription| async move {
                tokio::select! {
                    event = subscription.next() => {
                        let event = event?;
                        Some((Ok(response(
                            event.id, event.occurred_at, event.payload, event.cursor,
                        )), subscription))
                    }
                    _ = tokio::time::sleep(HEARTBEAT) => {
                        Some((Ok(response(
                            Uuid::now_v7(), OffsetDateTime::now_utc(),
                            Payload::Heartbeat(Box::default()), None,
                        )), subscription))
                    }
                }
            }),
        );
        Ok(Response::new(Box::pin(stream)))
    }
}

/// The reconnect cursor is the UUIDv7 id of a stored notification.
pub fn parse_cursor(value: &str) -> Result<Option<Uuid>, ConnectError> {
    if value.is_empty() {
        return Ok(None);
    }
    Uuid::parse_str(value)
        .map(Some)
        .map_err(|_| connect_error(AppError::BadRequest("invalid cursor".into())))
}

/// Wraps a typed payload in the versioned envelope and response.
fn response(
    id: Uuid,
    occurred_at: OffsetDateTime,
    payload: Payload,
    cursor: Option<Uuid>,
) -> WatchResponse {
    WatchResponse {
        event: EventEnvelope {
            id: id.to_string(),
            occurred_at: format_rfc3339(occurred_at),
            payload: Some(payload),
            ..Default::default()
        }
        .into(),
        cursor: cursor.map(|id| id.to_string()).unwrap_or_default(),
        ..Default::default()
    }
}
