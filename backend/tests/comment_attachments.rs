//! Files on comments.

mod common;

use common::{
    TestApp,
    attachments::{PNG, comment_files},
    collaboration::{add_comment, comment, comments_of},
    tasks::{Board, create},
};
use lava_up::users::model::Role;
use sqlx::PgPool;

#[sqlx::test]
async fn authors_attach_files_to_their_comments_and_they_go_with_them(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;
    let id = create(&admin, &board.group, "Login").await;
    let note = add_comment(&developer, &id, "See the screenshot").await;
    let note = note["id"].as_str().unwrap();

    admin
        .post_bytes(&comment_files(note, "shot.png"), PNG.to_vec())
        .await
        .assert_status(403);
    let file = developer
        .post_bytes(&comment_files(note, "shot.png"), PNG.to_vec())
        .await;
    file.assert_status(201);
    assert_eq!(file.body["comment_id"], note);

    let listed = developer.get(&comments_of(&id)).await;
    let attached = &listed.body["items"][0]["attachments"];
    assert_eq!(attached[0]["filename"], "shot.png");
    assert_eq!(attached[0]["content_type"], "image/png");

    developer.delete(&comment(note)).await.assert_status(204);
    assert!(
        app.files.keys().is_empty(),
        "the comment's file left the store"
    );
    let files = developer
        .get(&format!("/api/v1/tasks/{id}/attachments"))
        .await;
    assert_eq!(files.body["items"], serde_json::json!([]));
}
