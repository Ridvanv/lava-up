//! Who can read and change a group's statuses, and the database's own rules.

mod common;

use common::{
    TestApp,
    groups::{join_group, join_workspace},
    statuses::{id_of, list, status, statuses_of},
    workspaces,
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn group_members_read_and_only_status_managers_change(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (manager_id, manager) = app.logged_in("pm@example.com", Role::ProjectManager).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let (colleague_id, colleague) = app
        .logged_in("other@example.com", Role::ProjectManager)
        .await;
    let workspace = workspaces::create(&admin, "Engineering").await;
    for user_id in [manager_id, developer_id, colleague_id] {
        join_workspace(&admin, &workspace, user_id).await;
    }
    let group_id = common::groups::create(&manager, &workspace, "Backend").await;
    join_group(&manager, &group_id, developer_id).await;
    let to_do = id_of(&list(&admin, &group_id).await, "To Do").to_owned();
    let new_status = json!({ "name": "Blocked", "color": "#ef4444", "category": "cancelled" });

    // A developer in the group reads the workflow but cannot change it.
    assert_eq!(list(&developer, &group_id).await.len(), 4);
    developer.get(&status(&to_do)).await.assert_status(200);
    developer
        .post(&statuses_of(&group_id), new_status.clone())
        .await
        .assert_status(403);
    developer
        .patch(&status(&to_do), json!({ "name": "Open" }))
        .await
        .assert_status(403);

    // A project manager outside the group: it does not exist for them.
    colleague
        .get(&statuses_of(&group_id))
        .await
        .assert_status(404);
    colleague.get(&status(&to_do)).await.assert_status(404);
    colleague
        .post(&statuses_of(&group_id), new_status.clone())
        .await
        .assert_status(404);

    // The project manager in the group manages it.
    manager
        .post(&statuses_of(&group_id), new_status)
        .await
        .assert_status(201);
    manager
        .patch(&status(&to_do), json!({ "name": "Open" }))
        .await
        .assert_status(200);
}

#[sqlx::test]
async fn statuses_of_archived_groups_are_read_only(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let workspace = workspaces::create(&admin, "Engineering").await;
    let group_id = common::groups::create(&admin, &workspace, "Backend").await;
    let progress = id_of(&list(&admin, &group_id).await, "In Progress").to_owned();
    admin
        .post(&format!("/api/v1/groups/{group_id}/archive"), json!({}))
        .await
        .assert_status(200);

    assert_eq!(list(&admin, &group_id).await.len(), 4);
    let attempts = [
        admin
            .post(
                &statuses_of(&group_id),
                json!({ "name": "New", "color": "#000000", "category": "active" }),
            )
            .await,
        admin
            .patch(&status(&progress), json!({ "name": "Doing" }))
            .await,
        admin
            .post(&format!("{}/archive", status(&progress)), json!({}))
            .await,
        admin.delete(&status(&progress)).await,
    ];
    for attempt in attempts {
        attempt.assert_status(409);
    }
}

#[sqlx::test]
async fn the_database_keeps_exactly_one_usable_default(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let group_id = common::statuses::group(&admin).await;
    let group_id = uuid::Uuid::parse_str(&group_id).unwrap();

    let no_default = sqlx::query!(
        "UPDATE workspaces.statuses SET is_default = false WHERE group_id = $1",
        group_id
    )
    .execute(&app.db)
    .await;
    assert!(no_default.is_err(), "a group was left without a default");

    let two_defaults = sqlx::query!(
        "UPDATE workspaces.statuses SET is_default = true WHERE group_id = $1",
        group_id
    )
    .execute(&app.db)
    .await;
    assert!(two_defaults.is_err(), "a group got two defaults");

    let archived_default = sqlx::query!(
        "UPDATE workspaces.statuses SET archived_at = now() WHERE group_id = $1 AND is_default",
        group_id
    )
    .execute(&app.db)
    .await;
    assert!(archived_default.is_err(), "the default was archived");
}
