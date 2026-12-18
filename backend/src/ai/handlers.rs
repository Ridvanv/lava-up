//! AI endpoints. Settings are for admins (`users.manage`); generating documents needs the work
//! to be visible to the caller.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use sqlx::PgPool;
use uuid::Uuid;

use super::{
    client::{self, Prompt},
    delivery::{self, Requester, Services},
    dto::{
        AiModelsResponse, AiRunResponse, AiSettingsResponse, AiStatusResponse, AiTestResponse,
        CreateDeliveryDocumentRequest, ListAiModelsRequest, UpdateAiSettingsRequest,
    },
};
use crate::{
    audit::AuditContext,
    auth::{
        AuthSession, Authorized,
        require::{ManageUsers, ViewWork},
    },
    chat::ChatService,
    docs::DocService,
    error::{AppError, AppResult},
    http::{
        extract::{ApiJson, ClientInfo},
        paths::ai as path,
    },
    settings::SettingsService,
};

type Admin = Authorized<ManageUsers>;

/// Whether AI features are set up, and with which provider and model.
#[utoipa::path(get, path = path::STATUS, tag = "ai",
    responses((status = 200, body = AiStatusResponse), (status = 401)))]
pub async fn status(
    State(settings): State<SettingsService>,
    _session: AuthSession,
) -> AppResult<Json<AiStatusResponse>> {
    Ok(Json(settings.ai_status().await?))
}

/// The AI provider settings. The API key is never returned, only its last characters.
#[utoipa::path(get, path = path::SETTINGS, tag = "ai",
    responses((status = 200, body = AiSettingsResponse), (status = 401), (status = 403)))]
pub async fn settings(
    State(settings): State<SettingsService>,
    _caller: Admin,
) -> AppResult<Json<AiSettingsResponse>> {
    Ok(Json(settings.ai_settings().await?))
}

/// Saves the provider, model and API key.
#[utoipa::path(put, path = path::SETTINGS, tag = "ai", request_body = UpdateAiSettingsRequest,
    responses((status = 204), (status = 401), (status = 403), (status = 422)))]
pub async fn update_settings(
    State(settings): State<SettingsService>,
    caller: Admin,
    client: ClientInfo,
    ApiJson(body): ApiJson<UpdateAiSettingsRequest>,
) -> AppResult<StatusCode> {
    let ctx = AuditContext::user(caller.session.user.id, &client);
    settings.update_ai(ctx, body).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Removes the provider and key: AI features are off.
#[utoipa::path(delete, path = path::SETTINGS, tag = "ai",
    responses((status = 204), (status = 401), (status = 403)))]
pub async fn clear_settings(
    State(settings): State<SettingsService>,
    caller: Admin,
    client: ClientInfo,
) -> AppResult<StatusCode> {
    settings
        .clear_ai(AuditContext::user(caller.session.user.id, &client))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The models the given key (or the saved one) can use at the provider.
#[utoipa::path(post, path = path::MODELS, tag = "ai", request_body = ListAiModelsRequest,
    responses((status = 200, body = AiModelsResponse), (status = 401), (status = 403),
        (status = 409), (status = 422)))]
pub async fn models(
    State(settings): State<SettingsService>,
    _caller: Admin,
    ApiJson(body): ApiJson<ListAiModelsRequest>,
) -> AppResult<Json<AiModelsResponse>> {
    let key = settings
        .ai_key_for(body.provider, body.api_key.as_deref())
        .await?
        .ok_or_else(|| AppError::field("api_key", "Enter an API key first."))?;
    Ok(Json(AiModelsResponse {
        models: client::models(body.provider, &key).await?,
    }))
}

/// Sends a short request with the saved provider, model and key.
#[utoipa::path(post, path = path::TEST, tag = "ai",
    responses((status = 200, body = AiTestResponse), (status = 401), (status = 403)))]
pub async fn test(
    State(settings): State<SettingsService>,
    _caller: Admin,
) -> AppResult<Json<AiTestResponse>> {
    let Some(config) = settings.ai_config().await? else {
        return Ok(Json(AiTestResponse {
            ok: false,
            message: "Choose a provider, a model and an API key first.".into(),
        }));
    };
    let answer = client::complete(
        &config,
        Prompt {
            system: "Answer with one short sentence.",
            user: "Say that the connection works.",
            max_tokens: 1024,
        },
    )
    .await;
    Ok(Json(match answer {
        Ok(_) => AiTestResponse {
            ok: true,
            message: format!(
                "{} answered with {}.",
                config.provider.label(),
                config.model
            ),
        },
        Err(AppError::Conflict(message)) => AiTestResponse { ok: false, message },
        Err(error) => return Err(error),
    }))
}

/// Starts writing a delivery document from the work notes of a list's tasks in acceptance or
/// done. It is saved as a doc of the list and posted in the space's channel; poll the run.
#[utoipa::path(post, path = path::DELIVERY_DOCUMENTS, tag = "ai",
    request_body = CreateDeliveryDocumentRequest,
    responses((status = 202, body = AiRunResponse), (status = 401), (status = 404),
        (status = 409), (status = 422)))]
pub async fn create_delivery_document(
    State(db): State<PgPool>,
    State(docs): State<DocService>,
    State(chat): State<ChatService>,
    State(settings): State<SettingsService>,
    caller: Authorized<ViewWork>,
    ApiJson(body): ApiJson<CreateDeliveryDocumentRequest>,
) -> AppResult<(StatusCode, Json<AiRunResponse>)> {
    let run = delivery::start(
        Services {
            db,
            docs,
            chat,
            settings,
        },
        Requester {
            viewer: caller.viewer(),
            name: caller.session.user.display_name.clone(),
        },
        body,
    )
    .await?;
    Ok((StatusCode::ACCEPTED, Json(run)))
}

/// The caller's ten latest AI documents, newest first.
#[utoipa::path(get, path = path::RUNS, tag = "ai",
    responses((status = 200, body = Vec<AiRunResponse>), (status = 401)))]
pub async fn runs(
    State(db): State<PgPool>,
    caller: Authorized<ViewWork>,
) -> AppResult<Json<Vec<AiRunResponse>>> {
    Ok(Json(
        delivery::runs::list(&db, caller.viewer().user_id, None, 10).await?,
    ))
}

/// One of the caller's AI documents.
#[utoipa::path(get, path = path::RUN, tag = "ai", params(("id" = Uuid, Path)),
    responses((status = 200, body = AiRunResponse), (status = 401), (status = 404)))]
pub async fn run(
    State(db): State<PgPool>,
    caller: Authorized<ViewWork>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<AiRunResponse>> {
    delivery::runs::list(&db, caller.viewer().user_id, Some(id), 1)
        .await?
        .pop()
        .map(Json)
        .ok_or(AppError::NotFound)
}
