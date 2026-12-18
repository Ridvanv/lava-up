//! Links between tasks: blocks, blocked by and relates to.

mod common;

use common::{
    TestApp,
    collaboration::{activity_kinds, links_of},
    groups,
    tasks::{Board, assignee, create},
};
use lava_up::users::model::Role;
use serde_json::{Value, json};
use sqlx::PgPool;

/// `(relation, other task id)` of each link of a task.
fn relations(list: &Value) -> Vec<(String, String)> {
    list["items"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|link| {
            let relation = link["relation"].as_str().unwrap_or_default().to_owned();
            let other = link["task"]["id"].as_str().unwrap_or_default().to_owned();
            (relation, other)
        })
        .collect()
}

#[sqlx::test]
async fn links_read_from_both_sides_and_are_unique_per_pair(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let api = groups::create(&admin, &board.workspace, "Api").await;
    let design = create(&admin, &board.group, "Design").await;
    let build = create(&admin, &api, "Build").await;
    let docs = create(&admin, &board.group, "Docs").await;

    let blocks = json!({ "task_id": build, "relation": "blocks" });
    let created = admin.post(&links_of(&design), blocks).await;
    created.assert_status(201);
    assert_eq!(created.body["relation"], "blocks");
    assert_eq!(created.body["task"]["title"], "Build");
    let relates = json!({ "task_id": design, "relation": "relates_to" });
    admin
        .post(&links_of(&docs), relates)
        .await
        .assert_status(201);

    assert_eq!(
        relations(&admin.get(&links_of(&build)).await.body),
        [("blocked_by".to_owned(), design.clone())]
    );
    let from_design = relations(&admin.get(&links_of(&design)).await.body);
    assert_eq!(
        from_design,
        [
            ("blocks".to_owned(), build.clone()),
            ("relates_to".to_owned(), docs.clone())
        ]
    );

    for (from, body) in [
        (&build, json!({ "task_id": design, "relation": "blocks" })),
        (
            &build,
            json!({ "task_id": design, "relation": "blocked_by" }),
        ),
        (
            &design,
            json!({ "task_id": docs, "relation": "relates_to" }),
        ),
    ] {
        admin.post(&links_of(from), body).await.assert_status(409);
    }
    let own = admin
        .post(
            &links_of(&design),
            json!({ "task_id": design, "relation": "blocks" }),
        )
        .await;
    own.assert_status(422);
    let other_board = Board::new(&admin).await;
    let elsewhere = create(&admin, &other_board.group, "Elsewhere").await;
    admin
        .post(
            &links_of(&design),
            json!({ "task_id": elsewhere, "relation": "relates_to" }),
        )
        .await
        .assert_status(422);

    // The timeline's dependency list for the group, and history on both tasks.
    let dependencies = admin
        .get(&format!(
            "/api/v1/groups/{}/task-links?kind=blocks",
            board.group
        ))
        .await;
    let items = dependencies.body["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(
        (
            items[0]["source_task_id"].as_str(),
            items[0]["target_task_id"].as_str()
        ),
        (Some(design.as_str()), Some(build.as_str()))
    );
    assert!(
        activity_kinds(&admin, &build)
            .await
            .contains(&"link_added".to_owned())
    );

    let link_id = created.body["id"].as_str().unwrap();
    admin
        .delete(&format!("/api/v1/task-links/{link_id}"))
        .await
        .assert_status(204);
    assert!(relations(&admin.get(&links_of(&build)).await.body).is_empty());
    assert!(
        activity_kinds(&admin, &design)
            .await
            .contains(&"link_removed".to_owned())
    );
}

#[sqlx::test]
async fn links_need_edit_rights_and_stay_hidden_without_access_to_both_tasks(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;
    let secret_group = groups::create(&admin, &board.workspace, "Secret").await;
    let mine = create(&admin, &board.group, "Mine").await;
    let theirs = create(&admin, &board.group, "Theirs").await;
    let secret = create(&admin, &secret_group, "Secret").await;

    let body = json!({ "task_id": theirs, "relation": "relates_to" });
    developer
        .post(&links_of(&mine), body.clone())
        .await
        .assert_status(403);
    admin
        .put(&assignee(&mine, developer_id), json!({}))
        .await
        .assert_status(200);
    developer
        .post(&links_of(&mine), body)
        .await
        .assert_status(201);
    developer
        .post(
            &links_of(&mine),
            json!({ "task_id": secret, "relation": "blocks" }),
        )
        .await
        .assert_status(422);

    // A link to a task the developer cannot see is hidden from them.
    admin
        .post(
            &links_of(&mine),
            json!({ "task_id": secret, "relation": "blocks" }),
        )
        .await
        .assert_status(201);
    assert_eq!(
        relations(&developer.get(&links_of(&mine)).await.body).len(),
        1
    );
    assert_eq!(relations(&admin.get(&links_of(&mine)).await.body).len(), 2);
    let group_links = developer
        .get(&format!("/api/v1/groups/{}/task-links", board.group))
        .await;
    assert_eq!(group_links.body["items"].as_array().unwrap().len(), 1);
    developer.get(&links_of(&secret)).await.assert_status(404);
}
