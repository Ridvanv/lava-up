//! Mentioning a user on a page notifies them once. The notification's
//! resource type `page` used to be refused by a check constraint, so every
//! page with a mention failed with `500`.

mod common;

use common::{
    TestApp,
    docs::{create_doc, create_page, id},
    tasks::Board,
};
use lava_up::users::model::Role;
use sqlx::PgPool;

#[sqlx::test]
async fn a_page_mention_notifies_the_mentioned_user(db: PgPool) {
    let app = TestApp::new(db);
    let (admin_id, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;
    let doc_id = id(&create_doc(&admin, &board.workspace, "Runbook", Some(&board.group)).await);

    let page = create_page(
        &admin,
        &doc_id,
        "Handover",
        &format!("Over to [@Dev](user:{developer_id})."),
    )
    .await;

    let notifications = developer.get("/api/v1/notifications").await;
    notifications.assert_status(200);
    let items = notifications.body["items"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let mentions: Vec<_> = items
        .iter()
        .filter(|item| item["resource_type"] == "page")
        .collect();
    assert_eq!(mentions.len(), 1);
    assert_eq!(mentions[0]["resource_id"], page["id"]);
    assert_eq!(
        mentions[0]["actor_id"],
        serde_json::json!(admin_id.to_string())
    );
}
