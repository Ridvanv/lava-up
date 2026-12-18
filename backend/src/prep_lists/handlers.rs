//! HTTP handlers for prep lists. Reading needs `work.view`; changes need `sprints.manage`.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use sqlx::PgPool;
use uuid::Uuid;

use super::{
    dto::{CreatePrepListRequest, PrepListFields, PrepListResponse, UpdatePrepListRequest},
    service,
};
use crate::{
    auth::{
        Authorized,
        require::{ManageSprints, ViewWork},
    },
    error::AppResult,
    http::{extract::ApiJson, paths},
};

/// Every prep list, by name, with its steps and the projects that use it by default.
#[utoipa::path(
    get, path = paths::prep_lists::COLLECTION, tag = "prep_lists",
    responses((status = 200, body = Vec<PrepListResponse>), (status = 401))
)]
pub async fn list(
    State(db): State<PgPool>,
    _caller: Authorized<ViewWork>,
) -> AppResult<Json<Vec<PrepListResponse>>> {
    Ok(Json(service::list(&db, None).await?))
}

/// Creates a prep list, optionally as the default of some projects. Requires `sprints.manage`.
#[utoipa::path(
    post, path = paths::prep_lists::COLLECTION, tag = "prep_lists",
    request_body = CreatePrepListRequest,
    responses(
        (status = 201, body = PrepListResponse), (status = 403),
        (status = 404, description = "A project does not exist or is archived"),
        (status = 409, description = "Name taken"),
        (status = 422, description = "Invalid name or steps"),
    )
)]
pub async fn create(
    State(db): State<PgPool>,
    caller: Authorized<ManageSprints>,
    ApiJson(body): ApiJson<CreatePrepListRequest>,
) -> AppResult<(StatusCode, Json<PrepListResponse>)> {
    let fields =
        PrepListFields::parse(Some(&body.name), Some(&body.steps), Some(&body.project_ids))?;
    let list = service::create(&db, caller.session.user.id, fields).await?;
    Ok((StatusCode::CREATED, Json(list)))
}

/// Renames a prep list, replaces its steps, or changes which projects use it by default.
/// Requires `sprints.manage`.
#[utoipa::path(
    patch, path = paths::prep_lists::ITEM, tag = "prep_lists",
    params(("id" = Uuid, Path, description = "Prep list id")),
    request_body = UpdatePrepListRequest,
    responses(
        (status = 200, body = PrepListResponse), (status = 403),
        (status = 404, description = "No such list, or a project does not exist"),
        (status = 409, description = "Name taken"), (status = 422),
    )
)]
pub async fn update(
    State(db): State<PgPool>,
    _caller: Authorized<ManageSprints>,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<UpdatePrepListRequest>,
) -> AppResult<Json<PrepListResponse>> {
    let fields = PrepListFields::parse(
        body.name.as_deref(),
        body.steps.as_deref(),
        body.project_ids.as_deref(),
    )?;
    Ok(Json(service::update(&db, id, fields).await?))
}

/// Deletes a prep list; its projects fall back to no default. Sprints that started with it keep
/// their checklist. Requires `sprints.manage`.
#[utoipa::path(
    delete, path = paths::prep_lists::ITEM, tag = "prep_lists",
    params(("id" = Uuid, Path, description = "Prep list id")),
    responses((status = 204), (status = 403), (status = 404))
)]
pub async fn delete(
    State(db): State<PgPool>,
    _caller: Authorized<ManageSprints>,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    service::delete(&db, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
