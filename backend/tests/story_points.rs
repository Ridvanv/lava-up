//! Story points on tasks and the workspace's point scale.

mod common;

use common::{
    TestApp,
    tasks::{Board, assignee, create_with, task, tasks_of},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

fn point_scale(workspace_id: &str) -> String {
    format!("/api/v1/workspaces/{workspace_id}/point-scale")
}

#[sqlx::test]
async fn workspaces_have_one_point_scale_that_admins_change(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (manager_id, manager) = app.logged_in("pm@example.com", Role::ProjectManager).await;
    let (_, stranger) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, manager_id).await;
    let path = point_scale(&board.workspace);

    let default = manager.get(&path).await;
    default.assert_status(200);
    assert_eq!(default.body["values"], json!([1, 2, 3, 5, 8, 13, 21]));
    stranger.get(&path).await.assert_status(404);
    manager
        .put(&path, json!({ "values": [1, 2, 4] }))
        .await
        .assert_status(403);

    let changed = admin.put(&path, json!({ "values": [8, 0, 1, 2, 4] })).await;
    changed.assert_status(200);
    assert_eq!(changed.body["values"], json!([0, 1, 2, 4, 8]));
    for invalid in [
        json!([]),
        json!([1, 1]),
        json!([101]),
        json!((0..21).collect::<Vec<_>>()),
    ] {
        let response = admin.put(&path, json!({ "values": invalid })).await;
        response.assert_status(422);
        assert!(response.body["error"]["fields"]["values"].is_string());
    }
    let audited: i64 = sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!" FROM ops.audit_events
           WHERE action = 'workspace_updated' AND details -> 'changed' ? 'point_scale'"#
    )
    .fetch_one(&app.db)
    .await
    .unwrap();
    assert_eq!(audited, 1);

    admin
        .post(
            &format!("/api/v1/workspaces/{}/archive", board.workspace),
            json!({}),
        )
        .await
        .assert_status(200);
    admin
        .put(&path, json!({ "values": [1] }))
        .await
        .assert_status(409);
}

#[sqlx::test]
async fn tasks_are_estimated_with_values_from_the_scale(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;

    let created = create_with(
        &admin,
        &board.group,
        json!({ "title": "Login", "story_points": 5 }),
    )
    .await;
    assert_eq!(created["story_points"], 5);
    let id = created["id"].as_str().unwrap();
    let off_scale = admin
        .post(
            &tasks_of(&board.group),
            json!({ "title": "Odd", "story_points": 4 }),
        )
        .await;
    off_scale.assert_status(422);
    let message = off_scale.body["error"]["fields"]["story_points"]
        .as_str()
        .unwrap();
    assert!(message.contains("1, 2, 3, 5, 8, 13, 21"), "{message}");

    // Assignees may estimate their own tasks; null removes the estimate.
    admin
        .put(&assignee(id, developer_id), json!({}))
        .await
        .assert_status(200);
    let edited = developer
        .patch(&task(id), json!({ "story_points": 8 }))
        .await;
    edited.assert_status(200);
    assert_eq!(edited.body["story_points"], 8);
    let cleared = developer
        .patch(&task(id), json!({ "story_points": null }))
        .await;
    assert!(cleared.body["story_points"].is_null());

    // A new scale keeps existing estimates; new ones must be on it.
    admin
        .patch(&task(id), json!({ "story_points": 13 }))
        .await
        .assert_status(200);
    admin
        .put(
            &point_scale(&board.workspace),
            json!({ "values": [1, 2, 4] }),
        )
        .await
        .assert_status(200);
    assert_eq!(admin.get(&task(id)).await.body["story_points"], 13);
    admin
        .patch(&task(id), json!({ "story_points": 3 }))
        .await
        .assert_status(422);
    admin
        .patch(&task(id), json!({ "story_points": 4 }))
        .await
        .assert_status(200);

    let history: Vec<serde_json::Value> = sqlx::query_scalar!(
        "SELECT details FROM tasks.task_activity WHERE kind = 'story_points_changed' ORDER BY id"
    )
    .fetch_all(&app.db)
    .await
    .unwrap();
    assert_eq!(history.first(), Some(&json!({ "from": 5, "to": 8 })));
    assert_eq!(history.len(), 4);
}
