//! Task kinds (milestone/task type).

mod common;

use common::{
    TestApp,
    tasks::{Board, create_with, id, task, tasks_of},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn tasks_have_a_kind_and_lists_can_filter_by_it(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;

    let normal = create_with(&admin, &board.group, json!({ "title": "Normal" })).await;
    assert_eq!(normal["kind"], "task");

    let milestone = create_with(
        &admin,
        &board.group,
        json!({ "title": "Release", "kind": "milestone" }),
    )
    .await;
    assert_eq!(milestone["kind"], "milestone");

    let listed = admin
        .get(&format!("{}?kind=milestone", tasks_of(&board.group)))
        .await;
    listed.assert_status(200);
    assert_eq!(listed.body["items"].as_array().unwrap().len(), 1);
    assert_eq!(listed.body["items"][0]["id"], milestone["id"]);

    let path = task(&id(&normal));
    let changed = admin.patch(&path, json!({ "kind": "milestone" })).await;
    changed.assert_status(200);
    assert_eq!(changed.body["kind"], "milestone", "body={}", changed.body);
}
