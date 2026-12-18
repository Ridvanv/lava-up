//! A doc page's files: list them, attach one, and delete one. Reading or
//! downloading a file goes through `/attachments/{id}`, which checks the page.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::{
    auth::{Authorized, require::ViewWork},
    docs::service::DocService,
    error::AppResult,
    http::{
        extract::{ApiQuery, FileUpload},
        paths,
    },
    pagination::Paginated,
    tasks::attachments::{
        AttachmentService,
        dto::{AttachmentResponse, UploadQuery},
        service::Upload,
    },
    workspaces::model::Viewer,
};

type Reader = Authorized<ViewWork>;

/// The page's files, oldest first. `404` if the page is not visible.
#[utoipa::path(
    get, path = paths::docs::PAGE_FILES, tag = "docs",
    params(("id" = Uuid, Path, description = "Page id")),
    responses((status = 200, body = Paginated<AttachmentResponse>), (status = 401), (status = 404))
)]
pub async fn list(
    State(attachments): State<AttachmentService>,
    caller: Reader,
    Path(page_id): Path<Uuid>,
) -> AppResult<Json<Paginated<AttachmentResponse>>> {
    let rows = attachments
        .of_page(Viewer::of(&caller.session), page_id)
        .await?;
    Ok(Json(Paginated {
        items: rows.into_iter().map(Into::into).collect(),
        next_cursor: None,
    }))
}

/// Attaches a file to a live page: the request body is the file. Anyone who
/// may see the doc may attach.
#[utoipa::path(
    post, path = paths::docs::PAGE_FILES, tag = "docs",
    params(("id" = Uuid, Path, description = "Page id"), UploadQuery),
    request_body(content = Vec<u8>, content_type = "application/octet-stream", description = "The file"),
    responses(
        (status = 201, body = AttachmentResponse), (status = 401), (status = 404),
        (status = 409, description = "100 files on the page, the workspace is full, or the page, doc or group is archived"),
        (status = 413, description = "Larger than the file size limit"),
        (status = 422, description = "Empty file or invalid filename"),
        (status = 503, description = "File storage unavailable"),
    )
)]
pub async fn upload(
    State(docs): State<DocService>,
    caller: Reader,
    Path(page_id): Path<Uuid>,
    ApiQuery(query): ApiQuery<UploadQuery>,
    content: FileUpload,
) -> AppResult<(StatusCode, Json<AttachmentResponse>)> {
    let upload = Upload {
        filename: query.into_filename()?,
        content: content.0,
    };
    let attachment = docs
        .upload_page_file(Viewer::of(&caller.session), page_id, upload)
        .await?;
    Ok((StatusCode::CREATED, Json(attachment.into())))
}

/// Deletes a page's file for good. Only its uploader may (`403` otherwise).
#[utoipa::path(
    delete, path = paths::docs::PAGE_FILE, tag = "docs",
    params(
        ("id" = Uuid, Path, description = "Page id"),
        ("attachment_id" = Uuid, Path, description = "File id"),
    ),
    responses(
        (status = 204), (status = 401), (status = 403, description = "Not the uploader"),
        (status = 404), (status = 409, description = "The page, doc or group is archived"),
    )
)]
pub async fn delete(
    State(docs): State<DocService>,
    caller: Reader,
    Path((page_id, attachment_id)): Path<(Uuid, Uuid)>,
) -> AppResult<StatusCode> {
    docs.delete_page_file(Viewer::of(&caller.session), page_id, attachment_id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
