mod common;

use common::{TestApp, groups, workspaces};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn task_group_link_crud_and_visibility(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let ws = workspaces::create(&admin, "Engineering").await;
    let g1 = groups::create(&admin, &ws, "API").await;
    let g2 = groups::create(&admin, &ws, "Web").await;

    let t = admin
        .post(
            &format!("/api/v1/groups/{g1}/tasks"),
            json!({"title":"Task A"}),
        )
        .await;
    t.assert_status(201);
    let task_id = t.body["id"].as_str().unwrap();
    assert_eq!(t.body["linked_group_ids"].as_array().unwrap().len(), 0);

    let link = admin
        .post(
            &format!("/api/v1/tasks/{task_id}/links"),
            json!({"group_id": g2}),
        )
        .await;
    link.assert_status(201);
    assert_eq!(link.body["group_id"], g2);

    let listed = admin.get(&format!("/api/v1/tasks/{task_id}/links")).await;
    listed.assert_status(200);
    assert_eq!(listed.body.as_array().unwrap().len(), 1);

    let got = admin.get(&format!("/api/v1/tasks/{task_id}")).await;
    got.assert_status(200);
    assert_eq!(got.body["linked_group_ids"][0], g2);

    // duplicate/idempotent conflict-safe
    let dup = admin
        .post(
            &format!("/api/v1/tasks/{task_id}/links"),
            json!({"group_id": g2}),
        )
        .await;
    assert!(dup.status == 201 || dup.status == 200 || dup.status == 409);

    let del = admin
        .delete(&format!("/api/v1/tasks/{task_id}/links/{g2}"))
        .await;
    del.assert_status(204);
    let listed2 = admin.get(&format!("/api/v1/tasks/{task_id}/links")).await;
    assert_eq!(listed2.body.as_array().unwrap().len(), 0);
}

#[sqlx::test]
async fn linked_task_appears_in_target_group_and_hierarchy(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let ws = workspaces::create(&admin, "Engineering").await;
    let g1 = groups::create(&admin, &ws, "API").await;
    let g2 = groups::create(&admin, &ws, "Web").await;
    let t = admin
        .post(
            &format!("/api/v1/groups/{g1}/tasks"),
            json!({"title":"Task A"}),
        )
        .await;
    t.assert_status(201);
    let task_id = t.body["id"].as_str().unwrap().to_string();

    let link = admin
        .post(
            &format!("/api/v1/tasks/{task_id}/links"),
            json!({"group_id": g2}),
        )
        .await;
    link.assert_status(201);

    let list_g2 = admin.get(&format!("/api/v1/groups/{g2}/tasks")).await;
    list_g2.assert_status(200);
    let items = list_g2.body["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["id"], task_id);
    assert_eq!(items[0]["is_linked"], true);

    let h = admin
        .get(&format!("/api/v1/workspaces/{ws}/hierarchy"))
        .await;
    h.assert_status(200);
    let root = h.body["root_groups"].as_array().unwrap();
    let g2_node = root.iter().find(|g| g["id"] == g2).unwrap();
    assert!(
        g2_node["linked_task_ids"]
            .as_array()
            .unwrap()
            .iter()
            .any(|id| id.as_str() == Some(task_id.as_str()))
    );
}
