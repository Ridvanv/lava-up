//! Files of doc pages: upload, download, referencing them from the page, and
//! deletion by the uploader.

mod common;

use common::{
    TestApp,
    attachments::{PNG, header},
    docs::{create_doc, create_page, id, page, page_file_list, page_files},
    tasks::Board,
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn page_files_are_uploaded_downloaded_and_deleted_by_their_uploader(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let (colleague_id, colleague) = app.logged_in("ana@example.com", Role::Developer).await;
    let (_, outsider) = app.logged_in("outsider@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;
    board.join(&admin, colleague_id).await;
    let doc_id = id(&create_doc(&developer, &board.workspace, "Runbook", Some(&board.group)).await);
    let page_id = id(&create_page(&developer, &doc_id, "Spec", "").await);

    let uploaded = developer
        .post_bytes(&page_files(&page_id, "diagram.png"), PNG.to_vec())
        .await;
    uploaded.assert_status(201);
    assert_eq!(uploaded.body["page_id"], page_id.as_str());
    assert!(uploaded.body["task_id"].is_null());
    let file_id = id(&uploaded.body);
    assert_eq!(
        developer.get(&page_file_list(&page_id)).await.body["items"]
            .as_array()
            .unwrap()
            .len(),
        1
    );

    // Members download it with the same headers as task files; outsiders get nothing.
    let download = colleague
        .get(&format!("/api/v1/attachments/{file_id}/content"))
        .await;
    download.assert_status(200);
    assert_eq!(download.raw, PNG);
    assert_eq!(header(&download, "x-content-type-options"), "nosniff");
    outsider
        .get(&format!("/api/v1/attachments/{file_id}/content"))
        .await
        .assert_status(404);
    outsider
        .get(&page_file_list(&page_id))
        .await
        .assert_status(404);

    // The page refers to its file; a file of another page is refused.
    developer
        .patch(
            &page(&page_id),
            json!({ "version": 1, "body": format!("![diagram](attachment:{file_id})") }),
        )
        .await
        .assert_status(200);
    let other_page = id(&create_page(&developer, &doc_id, "Other", "").await);
    developer
        .patch(
            &page(&other_page),
            json!({ "version": 1, "body": format!("![diagram](attachment:{file_id})") }),
        )
        .await
        .assert_status(422);

    // Only the uploader deletes; the file goes with the request.
    colleague
        .delete(&format!("/api/v1/pages/{page_id}/attachments/{file_id}"))
        .await
        .assert_status(403);
    developer
        .delete(&format!("/api/v1/pages/{page_id}/attachments/{file_id}"))
        .await
        .assert_status(204);
    assert!(
        developer.get(&page_file_list(&page_id)).await.body["items"]
            .as_array()
            .unwrap()
            .is_empty()
    );

    // An archived page takes no new files.
    developer
        .post(&format!("/api/v1/pages/{page_id}/archive"), json!({}))
        .await
        .assert_status(200);
    developer
        .post_bytes(&page_files(&page_id, "late.png"), PNG.to_vec())
        .await
        .assert_status(409);
}
