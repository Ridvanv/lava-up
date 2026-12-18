//! Listing, reading, downloading and deleting files.

use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use uuid::Uuid;

use super::{Editor, Reader};
use crate::{
    error::{AppError, AppResult},
    http::paths,
    pagination::Paginated,
    tasks::{
        attachments::{
            dto::{AttachmentResponse, content_disposition},
            service::AttachmentService,
        },
        service::TaskEditor,
    },
    workspaces::model::Viewer,
};

/// Stops a downloaded file from ever running as a page of this origin.
const DOWNLOAD_CSP: &str = "default-src 'none'; sandbox";

/// The task's files, its comments' files included (at most 100), oldest first.
#[utoipa::path(
    get, path = paths::attachments::TASK_FILES, tag = "attachments",
    params(("id" = Uuid, Path, description = "Task id")),
    responses((status = 200, body = Paginated<AttachmentResponse>), (status = 401), (status = 404))
)]
pub async fn of_task(
    State(attachments): State<AttachmentService>,
    caller: Reader,
    Path(task_id): Path<Uuid>,
) -> AppResult<Json<Paginated<AttachmentResponse>>> {
    let rows = attachments
        .of_task(Viewer::of(&caller.session), task_id)
        .await?;
    Ok(Json(Paginated {
        items: rows.into_iter().map(Into::into).collect(),
        next_cursor: None,
    }))
}

/// One file's metadata.
#[utoipa::path(
    get, path = paths::attachments::ITEM, tag = "attachments",
    params(("id" = Uuid, Path, description = "Attachment id")),
    responses((status = 200, body = AttachmentResponse), (status = 401), (status = 404))
)]
pub async fn get(
    State(attachments): State<AttachmentService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> AppResult<Json<AttachmentResponse>> {
    Ok(Json(
        attachments
            .get(Viewer::of(&caller.session), id)
            .await?
            .into(),
    ))
}

/// Download a file. Always served as a download (`Content-Disposition:
/// attachment`) with `nosniff` and a sandboxing CSP.
#[utoipa::path(
    get, path = paths::attachments::CONTENT, tag = "attachments",
    params(("id" = Uuid, Path, description = "Attachment id")),
    responses(
        (status = 200, description = "The file", content_type = "application/octet-stream"),
        (status = 401), (status = 404), (status = 503, description = "File storage unavailable"),
    )
)]
pub async fn content(
    State(attachments): State<AttachmentService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> AppResult<Response> {
    let (attachment, bytes) = attachments
        .download(Viewer::of(&caller.session), id)
        .await?;
    let header_value = |value: &str| {
        HeaderValue::from_str(value).map_err(|error| AppError::Internal(error.into()))
    };
    let headers = [
        (
            header::CONTENT_TYPE,
            header_value(&attachment.content_type)?,
        ),
        (
            header::CONTENT_DISPOSITION,
            header_value(&content_disposition(&attachment.filename))?,
        ),
        (
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_static(DOWNLOAD_CSP),
        ),
    ];
    Ok((headers, bytes).into_response())
}

/// Delete a file for good. The uploader or `tasks.manage`.
#[utoipa::path(
    delete, path = paths::attachments::ITEM, tag = "attachments",
    params(("id" = Uuid, Path, description = "Attachment id")),
    responses(
        (status = 204), (status = 403), (status = 404),
        (status = 409, description = "The task, group or workspace is archived"),
    )
)]
pub async fn delete(
    State(attachments): State<AttachmentService>,
    caller: Editor,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    attachments
        .delete(TaskEditor::of(&caller.session), id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
