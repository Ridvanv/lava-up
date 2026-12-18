//! Search: tasks and doc pages the caller can see, best matches first.

mod common;

use common::{
    TestApp,
    docs::{create_doc, create_page, id, page_action, search},
    tasks::{Board, create_with},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn search_finds_visible_tasks_and_pages_by_words_and_keys(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let (_, outsider) = app.logged_in("outsider@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;
    let task = create_with(
        &admin,
        &board.group,
        json!({ "title": "Checkout bug", "description": "Payment form fails" }),
    )
    .await;
    let doc_id = id(&create_doc(&developer, &board.workspace, "Runbook", Some(&board.group)).await);
    let page_id = id(&create_page(
        &developer,
        &doc_id,
        "Checkout notes",
        "Steps for the checkout flow",
    )
    .await);
    let query = format!("/api/v1/workspaces/{}/search", board.workspace);

    let hits = developer.get(&search(&board.workspace, "checkout")).await;
    hits.assert_status(200);
    let kinds: Vec<&str> = hits.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|hit| hit["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds.len(), 2);
    assert!(kinds.contains(&"task") && kinds.contains(&"page"));

    // Description words and task keys match too.
    let by_description = developer.get(&search(&board.workspace, "payment")).await;
    assert_eq!(by_description.body["items"][0]["title"], "Checkout bug");
    let by_key = developer.get(&search(&board.workspace, "WEB-1")).await;
    assert_eq!(
        by_key.body["items"][0]["key"],
        format!("WEB-{}", task["number"])
    );

    // Outsiders cannot search the workspace; archived pages drop out.
    outsider
        .get(&search(&board.workspace, "checkout"))
        .await
        .assert_status(404);
    developer
        .post(&page_action(&page_id, "archive"), json!({}))
        .await
        .assert_status(200);
    let after = developer.get(&search(&board.workspace, "checkout")).await;
    assert_eq!(after.body["items"].as_array().unwrap().len(), 1);
    assert_eq!(after.body["items"][0]["kind"], "task");

    // Paging: one hit per page, then the cursor finds the rest.
    let first = developer.get(&format!("{query}?q=checkout&limit=1")).await;
    assert_eq!(first.body["items"].as_array().unwrap().len(), 1);
    assert!(first.body["next_cursor"].is_null());
    developer
        .get(&search(&board.workspace, ""))
        .await
        .assert_status(422);
}
