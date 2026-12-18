//! Page content: versions, conflicts, revisions, the Markdown rules, and backlinks.

mod common;

use common::{
    TestApp,
    docs::{
        backlinks, create_doc, create_page, id, page, page_action, revision, revision_restore,
        revisions,
    },
    groups,
    tasks::{Board, create_with, id as task_id_of},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn saves_name_the_version_they_started_from(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;
    let doc_id = id(&create_doc(&developer, &board.workspace, "Runbook", Some(&board.group)).await);
    let page_id = id(&create_page(&developer, &doc_id, "Plan", "").await);

    let saved = developer
        .patch(
            &page(&page_id),
            json!({ "version": 1, "body": "# Plan\n\n- one" }),
        )
        .await;
    saved.assert_status(200);
    assert_eq!(saved.body["version"], 2);

    // The same starting version again is stale: the current version comes back.
    let stale = developer
        .patch(&page(&page_id), json!({ "version": 1, "body": "other" }))
        .await;
    stale.assert_status(409);
    assert_eq!(stale.error_code(), "stale_version");
    assert_eq!(stale.body["error"]["fields"]["current_version"], "2");

    // A title-only edit bumps the version; saving the same content again does not.
    let renamed = developer
        .patch(&page(&page_id), json!({ "version": 2, "title": "Plan v2" }))
        .await;
    assert_eq!(renamed.body["version"], 3);
    let unchanged = developer
        .patch(&page(&page_id), json!({ "version": 3, "title": "Plan v2" }))
        .await;
    unchanged.assert_status(200);
    assert_eq!(unchanged.body["version"], 3);

    // Every version is kept, oldest first; an old one can be restored as a new version.
    let history = developer.get(&revisions(&page_id)).await;
    let versions: Vec<i64> = history.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["version"].as_i64().unwrap())
        .collect();
    assert_eq!(versions, [1, 2, 3]);
    assert_eq!(history.body["items"][0]["author_name"], "Test User");
    let first = developer.get(&revision(&page_id, 1)).await;
    assert_eq!(first.body["body"], "");
    let restored = developer
        .post(&revision_restore(&page_id, 1), json!({}))
        .await;
    restored.assert_status(200);
    assert_eq!(restored.body["version"], 4);
    assert_eq!(restored.body["title"], "Plan");
    assert_eq!(restored.body["body"], "");
}

#[sqlx::test]
async fn bodies_with_raw_html_unsafe_links_or_foreign_references_are_refused(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;
    let doc_id = id(&create_doc(&developer, &board.workspace, "Runbook", Some(&board.group)).await);
    let page_id = id(&create_page(&developer, &doc_id, "Plan", "").await);

    // A group the developer is not in: its tasks exist in the workspace but are not theirs to see.
    let ops = groups::create_with_key(&admin, &board.workspace, "Ops", "OPS").await;
    let hidden = create_with(&admin, &ops, json!({ "title": "Hidden" })).await;
    let refused = [
        ("<b>bold</b> HTML", "raw HTML"),
        ("[click](javascript:alert(1))", "link scheme"),
        (
            "![pic](attachment:00000000-0000-7000-8000-000000000001)",
            "not attached",
        ),
        ("See [WEB-999](task:WEB-999)", "not a task you can see"),
        (
            &format!("See [Hidden](task:OPS-{})", hidden["number"]),
            "not a task you can see",
        ),
    ];
    for (body, reason) in refused {
        let response = developer
            .patch(&page(&page_id), json!({ "version": 1, "body": body }))
            .await;
        response.assert_status(422);
        assert!(
            response.body["error"]["fields"]["body"]
                .as_str()
                .unwrap()
                .contains(reason),
            "{body}: {}",
            response.body
        );
    }
    assert_eq!(developer.get(&page(&page_id)).await.body["version"], 1);
    developer
        .post(&common::docs::doc_pages(&doc_id), json!({ "title": "  " }))
        .await
        .assert_status(422);

    // A valid task link works, and the task lists the page as a backlink until the page is archived.
    let linked = create_with(&admin, &board.group, json!({ "title": "Login" })).await;
    let task_id = task_id_of(&linked);
    let linked = developer
        .patch(
            &page(&page_id),
            json!({ "version": 1, "body": "- [ ] Ship\n\nSee [WEB-1](task:WEB-1)" }),
        )
        .await;
    linked.assert_status(200);
    let links = developer.get(&backlinks(&task_id)).await;
    assert_eq!(links.body["items"][0]["page_id"], page_id.as_str());
    developer
        .post(&page_action(&page_id, "archive"), json!({}))
        .await
        .assert_status(200);
    assert!(
        developer.get(&backlinks(&task_id)).await.body["items"]
            .as_array()
            .unwrap()
            .is_empty()
    );
}

#[sqlx::test]
async fn a_page_links_at_most_one_hundred_tasks(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;
    let doc_id = id(&create_doc(&developer, &board.workspace, "Runbook", Some(&board.group)).await);
    let page_id = id(&create_page(&developer, &doc_id, "Plan", "").await);

    // The names are checked before any lookup, so no tasks need to exist.
    let many: String = (1..=101).map(|n| format!("[t](task:WEB-{n}) ")).collect();
    let refused = developer
        .patch(&page(&page_id), json!({ "version": 1, "body": many }))
        .await;
    refused.assert_status(422);
    assert!(
        refused.body["error"]["fields"]["body"]
            .as_str()
            .unwrap()
            .contains("at most 100 tasks")
    );
}
