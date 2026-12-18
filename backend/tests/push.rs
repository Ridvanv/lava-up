mod common;

use common::TestApp;
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn push_device_and_preference_flow(db: PgPool) {
    let app = TestApp::new(db);
    let (_id, client) = app.logged_in("dev@example.com", Role::Developer).await;

    let pref = client.get("/api/v1/push/preferences").await;
    pref.assert_status(200);
    assert_eq!(pref.body["push_enabled"], false);

    client
        .put("/api/v1/push/preferences", json!({"push_enabled": true}))
        .await
        .assert_status(200);

    let reg = client
        .post(
            "/api/v1/push/devices",
            json!({"platform":"android","token":"tok-1","app_id":"com.lavaup","device_name":"Pixel"}),
        )
        .await;
    reg.assert_status(200);
    let id = reg.body["id"].as_str().unwrap();
    assert_eq!(reg.body["platform"], "android");
    assert!(reg.body.get("token").is_none());

    let list = client.get("/api/v1/push/devices").await;
    list.assert_status(200);
    assert_eq!(list.body.as_array().unwrap().len(), 1);

    client
        .delete(&format!("/api/v1/push/devices/{id}"))
        .await
        .assert_status(204);

    client
        .delete("/api/v1/push/devices/00000000-0000-0000-0000-000000000000")
        .await
        .assert_status(404);

    // Ensure auth is required
    let anon = app.client();
    anon.get("/api/v1/push/preferences")
        .await
        .assert_status(401);
}
