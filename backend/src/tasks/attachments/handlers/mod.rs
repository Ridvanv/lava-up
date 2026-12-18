//! HTTP handlers for attachments. Listing and downloading need `work.view`
//! and access to the task; uploading needs `tasks.update_assigned` (the
//! service then requires `tasks.manage`, an assignment, or authorship of
//! the comment); deleting needs the uploader or `tasks.manage`.

pub mod files;

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::{
    dto::{AttachmentResponse, UploadQuery},
    service::{AttachmentService, Upload, UploadTarget},
};
use crate::{
    auth::{
        Authorized,
        require::{UpdateAssignedTasks, ViewWork},
    },
    error::AppResult,
    http::{
        extract::{ApiQuery, FileUpload},
        paths,
    },
    tasks::service::TaskEditor,
};

pub(super) type Reader = Authorized<ViewWork>;
pub(super) type Editor = Authorized<UpdateAssignedTasks>;

async fn upload(
    attachments: &AttachmentService,
    caller: &Editor,
    target: UploadTarget,
    query: UploadQuery,
    content: FileUpload,
) -> AppResult<(StatusCode, Json<AttachmentResponse>)> {
    let upload = Upload {
        filename: query.into_filename()?,
        content: content.0,
    };
    let attachment = attachments
        .upload(TaskEditor::of(&caller.session), target, upload)
        .await?;
    Ok((StatusCode::CREATED, Json(attachment.into())))
}

/// Attach a file to a task: the request body is the file. Requires edit
/// rights on the task.
#[utoipa::path(
    post, path = paths::attachments::TASK_FILES, tag = "attachments",
    params(("id" = Uuid, Path, description = "Task id"), UploadQuery),
    request_body(content = Vec<u8>, content_type = "application/octet-stream", description = "The file"),
    responses(
        (status = 201, body = AttachmentResponse), (status = 403), (status = 404),
        (status = 409, description = "100 files on the task, the workspace's storage is full, or something is archived"),
        (status = 413, description = "Larger than the file size limit"),
        (status = 422, description = "Empty file or invalid filename"),
        (status = 503, description = "File storage unavailable"),
    )
)]
pub async fn upload_to_task(
    State(attachments): State<AttachmentService>,
    caller: Editor,
    Path(task_id): Path<Uuid>,
    ApiQuery(query): ApiQuery<UploadQuery>,
    content: FileUpload,
) -> AppResult<(StatusCode, Json<AttachmentResponse>)> {
    upload(
        &attachments,
        &caller,
        UploadTarget::Task(task_id),
        query,
        content,
    )
    .await
}

/// Attach a file to your own comment: the request body is the file.
#[utoipa::path(
    post, path = paths::attachments::COMMENT_FILES, tag = "attachments",
    params(("id" = Uuid, Path, description = "Comment id"), UploadQuery),
    request_body(content = Vec<u8>, content_type = "application/octet-stream", description = "The file"),
    responses(
        (status = 201, body = AttachmentResponse), (status = 403, description = "Not your comment"),
        (status = 404), (status = 409), (status = 413), (status = 422), (status = 503),
    )
)]
pub async fn upload_to_comment(
    State(attachments): State<AttachmentService>,
    caller: Editor,
    Path(comment_id): Path<Uuid>,
    ApiQuery(query): ApiQuery<UploadQuery>,
    content: FileUpload,
) -> AppResult<(StatusCode, Json<AttachmentResponse>)> {
    upload(
        &attachments,
        &caller,
        UploadTarget::Comment(comment_id),
        query,
        content,
    )
    .await
}
