//! Files on tasks: upload, detection, download headers, limits and deletion.

mod common;

use common::{
    TestApp,
    attachments::{PNG, attachment, content, header, task_files, upload},
    collaboration::activity_kinds,
    tasks::{Board, assignee, create, task},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn files_are_stored_detected_and_downloaded_as_attachments(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let id = create(&admin, &board.group, "Login").await;

    let file = upload(&admin, &id, "screen%20shot.png", PNG).await;
    assert_eq!(file["filename"], "screen shot.png");
    assert_eq!(file["content_type"], "image/png");
    assert_eq!(file["size_bytes"], PNG.len());
    assert_eq!(file["checksum_sha256"].as_str().unwrap().len(), 64);
    let file_id = file["id"].as_str().unwrap();
    assert_eq!(admin.get(&task(&id)).await.body["attachment_count"], 1);
    assert_eq!(admin.get(&attachment(file_id)).await.body["id"], file_id);

    let download = admin.get(&content(file_id)).await;
    download.assert_status(200);
    assert_eq!(download.raw, PNG);
    assert_eq!(header(&download, "content-type"), "image/png");
    assert!(header(&download, "content-disposition").starts_with("attachment;"));
    assert_eq!(
        header(&download, "content-security-policy"),
        "default-src 'none'; sandbox"
    );
    assert_eq!(header(&download, "x-content-type-options"), "nosniff");

    // The client's claim about the type is ignored; markup never becomes HTML.
    let page = upload(&admin, &id, "page.html", b"<html><script>alert(1)</script>").await;
    assert_eq!(page["content_type"], "text/plain; charset=utf-8");

    let empty = admin
        .post_bytes(&task_files(&id, "empty.txt"), Vec::new())
        .await;
    empty.assert_status(422);
    assert!(empty.body["error"]["fields"]["file"].is_string());
    let bad_name = admin
        .post_bytes(&task_files(&id, "..%2Fpasswd"), b"x".to_vec())
        .await;
    bad_name.assert_status(422);
    assert!(bad_name.body["error"]["fields"]["filename"].is_string());
    let too_large = admin
        .post_bytes(&task_files(&id, "big.bin"), vec![0; 25 * 1024 * 1024 + 1])
        .await;
    too_large.assert_status(413);
    assert_eq!(too_large.error_code(), "payload_too_large");

    let listed = admin.get(&format!("/api/v1/tasks/{id}/attachments")).await;
    assert_eq!(listed.body["items"].as_array().unwrap().len(), 2);
    assert_eq!(app.files.keys().len(), 2);
    assert!(
        activity_kinds(&admin, &id)
            .await
            .contains(&"attachment_added".to_owned())
    );
}

#[sqlx::test]
async fn editors_attach_uploaders_and_managers_delete(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let (colleague_id, colleague) = app.logged_in("ana@example.com", Role::Developer).await;
    let (_, stranger) = app.logged_in("po@example.com", Role::ProductOwner).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;
    board.join(&admin, colleague_id).await;
    let id = create(&admin, &board.group, "Login").await;

    developer
        .post_bytes(&task_files(&id, "a.png"), PNG.to_vec())
        .await
        .assert_status(403);
    assert!(
        app.files.keys().is_empty(),
        "nothing is stored before the access check"
    );
    admin
        .put(&assignee(&id, developer_id), json!({}))
        .await
        .assert_status(200);
    admin
        .put(&assignee(&id, colleague_id), json!({}))
        .await
        .assert_status(200);
    let mine = upload(&developer, &id, "a.png", PNG).await;
    let mine = mine["id"].as_str().unwrap();
    let theirs = upload(&developer, &id, "b.png", PNG).await;
    let theirs = theirs["id"].as_str().unwrap();

    stranger.get(&content(mine)).await.assert_status(404);
    stranger.get(&attachment(mine)).await.assert_status(404);
    colleague.delete(&attachment(mine)).await.assert_status(403);
    developer.delete(&attachment(mine)).await.assert_status(204);
    admin.delete(&attachment(theirs)).await.assert_status(204);
    assert!(app.files.keys().is_empty(), "deleted files leave the store");
    assert!(
        activity_kinds(&admin, &id)
            .await
            .contains(&"attachment_removed".to_owned())
    );

    admin
        .post(&format!("{}/archive", task(&id)), json!({}))
        .await
        .assert_status(200);
    developer
        .post_bytes(&task_files(&id, "late.png"), PNG.to_vec())
        .await
        .assert_status(409);
    assert!(
        app.files.keys().is_empty(),
        "a refused upload leaves nothing behind"
    );
}

#[sqlx::test]
async fn the_workspace_quota_and_task_deletion_are_respected(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let parent = create(&admin, &board.group, "Parent").await;
    let child = common::tasks::create_with(
        &admin,
        &board.group,
        json!({ "title": "Child", "parent_task_id": parent }),
    )
    .await;
    let child = child["id"].as_str().unwrap();
    upload(&admin, &parent, "a.png", PNG).await;
    upload(&admin, child, "b.png", PNG).await;

    // Deleting the parent removes the subtree's rows and stored contents.
    admin.delete(&task(&parent)).await.assert_status(204);
    assert!(app.files.keys().is_empty());

    // Fill the quota (5 GB by default) with a recorded file, then upload.
    let other = create(&admin, &board.group, "Other").await;
    let full = 5_i64 * 1024 * 1024 * 1024;
    sqlx::query!(
        "INSERT INTO tasks.attachments (id, workspace_id, task_id, filename, content_type, size_bytes,
                                  checksum_sha256, object_key)
         SELECT uuidv7(), workspace_id, id, 'huge.bin', 'application/octet-stream', $2,
                repeat('0', 64), 'attachments/huge'
         FROM tasks.tasks WHERE id = $1",
        other.parse::<uuid::Uuid>().unwrap(),
        full,
    )
    .execute(&app.db)
    .await
    .unwrap();
    let refused = admin
        .post_bytes(&task_files(&other, "c.png"), PNG.to_vec())
        .await;
    refused.assert_status(409);
    assert!(
        app.files.keys().is_empty(),
        "the refused upload's object is removed again"
    );
}
