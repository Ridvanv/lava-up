mod common;

use common::{
    TestApp,
    docs::{create_doc, create_page, id, page},
    tasks::Board,
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

fn blocks_path(page_id: &str) -> String {
    format!("/api/v1/pages/{page_id}/blocks")
}

#[sqlx::test]
async fn get_blocks_projects_markdown_and_put_roundtrips(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (dev_id, dev) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, dev_id).await;
    let doc_id = id(&create_doc(&dev, &board.workspace, "Runbook", Some(&board.group)).await);
    let p = create_page(&dev, &doc_id, "Intro", "# Hello\n\nWorld").await;
    let pid = id(&p);

    let got = dev.get(&blocks_path(&pid)).await;
    got.assert_status(200);
    assert_eq!(got.body["page_id"], pid);
    assert!(got.body["blocks"].as_array().unwrap().len() >= 2);

    let blocks = got.body["blocks"].clone();
    let put = dev
        .put(
            &blocks_path(&pid),
            json!({"version": got.body["version"], "blocks": blocks}),
        )
        .await;
    put.assert_status(200);
    assert!(put.body["version"].as_i64().unwrap() >= 1);

    let page_after = dev.get(&page(&pid)).await;
    page_after.assert_status(200);
    assert!(page_after.body["body"].as_str().unwrap().contains("Hello"));
}

#[sqlx::test]
async fn put_blocks_rejects_stale_version(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (dev_id, dev) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, dev_id).await;
    let doc_id = id(&create_doc(&dev, &board.workspace, "Runbook", Some(&board.group)).await);
    let p = create_page(&dev, &doc_id, "Intro", "Hello").await;
    let pid = id(&p);
    let got = dev.get(&blocks_path(&pid)).await;
    let stale = dev
        .put(
            &blocks_path(&pid),
            json!({"version": 999, "blocks": got.body["blocks"]}),
        )
        .await;
    stale.assert_status(409);
}

#[sqlx::test]
async fn put_blocks_rejects_invalid_block_type(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (dev_id, dev) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, dev_id).await;
    let doc_id = id(&create_doc(&dev, &board.workspace, "Runbook", Some(&board.group)).await);
    let p = create_page(&dev, &doc_id, "Intro", "Hello").await;
    let pid = id(&p);
    let got = dev.get(&blocks_path(&pid)).await;
    let bad = dev.put(&blocks_path(&pid), json!({
        "version": got.body["version"],
        "blocks": [{"id": "00000000-0000-0000-0000-000000000001", "type": "evil_script", "rich_text": [{"text":"x"}]}]
    })).await;
    bad.assert_status(400);
}
