//! The workspace time zone: who reads and changes it, validation, archiving.

mod common;

use common::{TestApp, groups, tracking::time_zone, workspaces};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn the_time_zone_is_utc_until_an_admin_changes_it(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let (_, outsider) = app.logged_in("outsider@example.com", Role::Developer).await;
    let workspace = workspaces::create(&admin, "Platform").await;
    groups::join_workspace(&admin, &workspace, developer_id).await;

    let default = admin.get(&time_zone(&workspace)).await;
    default.assert_status(200);
    assert_eq!(default.body["time_zone"], "UTC");
    assert_eq!(
        developer.get(&time_zone(&workspace)).await.body["time_zone"],
        "UTC"
    );
    outsider
        .get(&time_zone(&workspace))
        .await
        .assert_status(404);

    // Only admins change it; the name must be one PostgreSQL knows.
    developer
        .put(
            &time_zone(&workspace),
            json!({ "time_zone": "Europe/Berlin" }),
        )
        .await
        .assert_status(403);
    for unknown in ["Mars/Olympus", "", "  "] {
        let rejected = admin
            .put(&time_zone(&workspace), json!({ "time_zone": unknown }))
            .await;
        rejected.assert_status(422);
        assert!(rejected.body["error"]["fields"]["time_zone"].is_string());
    }
    let changed = admin
        .put(
            &time_zone(&workspace),
            json!({ "time_zone": "Europe/Berlin" }),
        )
        .await;
    changed.assert_status(200);
    assert_eq!(changed.body["time_zone"], "Europe/Berlin");
    assert_eq!(
        developer.get(&time_zone(&workspace)).await.body["time_zone"],
        "Europe/Berlin"
    );
}

#[sqlx::test]
async fn an_archived_workspace_keeps_its_time_zone(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let workspace = workspaces::create(&admin, "Platform").await;
    admin
        .post(
            &format!("{}/{workspace}/archive", workspaces::WORKSPACES),
            json!({}),
        )
        .await
        .assert_status(200);

    admin
        .put(
            &time_zone(&workspace),
            json!({ "time_zone": "Europe/Berlin" }),
        )
        .await
        .assert_status(409);
    assert_eq!(
        admin.get(&time_zone(&workspace)).await.body["time_zone"],
        "UTC"
    );
}
