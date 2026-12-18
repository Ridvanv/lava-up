//! Pages: the tree, its order, moves, the depth limit, and archiving.

mod common;

use common::{
    TestApp,
    docs::{create_child, create_doc, create_page, doc_pages, id, page, page_action, titles},
    tasks::Board,
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn pages_nest_order_move_and_stop_at_the_depth_limit(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;
    let doc_id = id(&create_doc(&developer, &board.workspace, "Runbook", Some(&board.group)).await);

    let intro = create_page(&developer, &doc_id, "Intro", "").await;
    let intro_id = id(&intro);
    let setup = create_page(&developer, &doc_id, "Setup", "").await;
    let setup_id = id(&setup);
    let child = create_child(&developer, &doc_id, &intro_id, "Overview").await;
    let child_id = id(&child);
    assert_eq!(child["depth"], 1);
    assert_eq!(child["position"], 1);

    let top = developer.get(&doc_pages(&doc_id)).await;
    assert_eq!(titles(&top.body), ["Intro", "Setup"]);
    assert_eq!(top.body["items"][0]["child_count"], 1);
    let children = developer
        .get(&format!("{}?parent_page_id={intro_id}", doc_pages(&doc_id)))
        .await;
    assert_eq!(titles(&children.body), ["Overview"]);

    // Moving Setup under Intro, after Overview, makes it Overview's sibling.
    let moved = developer
        .post(
            &page_action(&setup_id, "move"),
            json!({ "parent_page_id": intro_id, "after_page_id": child_id }),
        )
        .await;
    moved.assert_status(200);
    assert_eq!(moved.body["depth"], 1);
    assert_eq!(moved.body["position"], 2);
    let under_intro = developer
        .get(&format!("{}?parent_page_id={intro_id}", doc_pages(&doc_id)))
        .await;
    assert_eq!(titles(&under_intro.body), ["Overview", "Setup"]);

    // A page cannot move under its own children, nor be placed after a page that is not its new sibling.
    developer
        .post(
            &page_action(&intro_id, "move"),
            json!({ "parent_page_id": child_id }),
        )
        .await
        .assert_status(422);
    let bad_sibling = developer
        .post(
            &page_action(&child_id, "move"),
            json!({ "parent_page_id": null, "after_page_id": setup_id }),
        )
        .await;
    bad_sibling.assert_status(422);
    assert!(bad_sibling.body["error"]["fields"]["after_page_id"].is_string());

    // Five levels (0 to 4) are allowed; a sixth is refused.
    let mut parent = child_id.clone();
    for level in 2..=4 {
        let deeper = create_child(&developer, &doc_id, &parent, &format!("Level {level}")).await;
        assert_eq!(deeper["depth"], level);
        parent = id(&deeper);
    }
    let too_deep = developer
        .post(
            &doc_pages(&doc_id),
            json!({ "title": "Too deep", "parent_page_id": parent }),
        )
        .await;
    too_deep.assert_status(422);
    assert!(too_deep.body["error"]["fields"]["parent_page_id"].is_string());
}

#[sqlx::test]
async fn archived_pages_leave_the_tree_until_restored(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;
    let doc_id = id(&create_doc(&developer, &board.workspace, "Runbook", Some(&board.group)).await);
    let kept = id(&create_page(&developer, &doc_id, "Kept", "").await);
    let dropped = id(&create_page(&developer, &doc_id, "Dropped", "").await);

    let archived = developer
        .post(&page_action(&dropped, "archive"), json!({}))
        .await;
    archived.assert_status(200);
    assert_eq!(archived.body["archived"], true);

    assert_eq!(
        titles(&developer.get(&doc_pages(&doc_id)).await.body),
        ["Kept"]
    );
    let archived_list = developer
        .get(&format!("{}?archived=true", doc_pages(&doc_id)))
        .await;
    assert_eq!(titles(&archived_list.body), ["Dropped"]);
    developer
        .patch(&page(&dropped), json!({ "version": 1, "title": "Edit" }))
        .await
        .assert_status(409);
    developer
        .post(
            &page_action(&kept, "move"),
            json!({ "parent_page_id": dropped }),
        )
        .await
        .assert_status(409);

    developer
        .post(&page_action(&dropped, "restore"), json!({}))
        .await
        .assert_status(200);
    assert_eq!(
        titles(&developer.get(&doc_pages(&doc_id)).await.body),
        ["Kept", "Dropped"]
    );
    developer.get(&page(&dropped)).await.assert_status(200);
}
