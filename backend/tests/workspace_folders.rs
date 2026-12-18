mod common;

use common::{TestApp, groups, workspaces};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn folder_crud_and_hierarchy(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let ws = workspaces::create(&admin, "Engineering").await;

    let folder = admin
        .post(
            &format!("/api/v1/workspaces/{ws}/folders"),
            json!({"name":"Backend"}),
        )
        .await;
    folder.assert_status(201);
    let folder_id = folder.body["id"].as_str().unwrap().to_string();

    let listed = admin.get(&format!("/api/v1/workspaces/{ws}/folders")).await;
    listed.assert_status(200);
    assert_eq!(listed.body.as_array().unwrap().len(), 1);

    let g1 = admin
        .post(
            &groups::groups_of(&ws),
            json!({"name":"API","key":"API","folder_id":folder_id}),
        )
        .await;
    g1.assert_status(201);
    let g1_id = g1.body["id"].as_str().unwrap();
    assert_eq!(g1.body["folder_id"], folder_id);

    let g2 = admin
        .post(&groups::groups_of(&ws), json!({"name":"Web","key":"WEB"}))
        .await;
    g2.assert_status(201);

    let h = admin
        .get(&format!("/api/v1/workspaces/{ws}/hierarchy"))
        .await;
    h.assert_status(200);
    assert_eq!(h.body["folders"].as_array().unwrap().len(), 1);
    assert_eq!(h.body["folders"][0]["groups"].as_array().unwrap().len(), 1);
    assert_eq!(h.body["root_groups"].as_array().unwrap().len(), 1);

    // cannot archive folder with active group
    let arch = admin
        .post(&format!("/api/v1/folders/{folder_id}/archive"), json!({}))
        .await;
    arch.assert_status(409);

    // move group to root then archive folder
    let moved = admin
        .patch(
            &format!("/api/v1/groups/{g1_id}"),
            json!({"folder_id": null}),
        )
        .await;
    moved.assert_status(200);
    assert!(moved.body["folder_id"].is_null());
    let arch2 = admin
        .post(&format!("/api/v1/folders/{folder_id}/archive"), json!({}))
        .await;
    arch2.assert_status(200);
}
