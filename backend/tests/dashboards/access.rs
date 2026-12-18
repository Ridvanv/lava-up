//! Private, workspace-shared and group dashboards are read with the
//! requesting viewer's access; hidden resources are `404`.

use crate::common::{TestApp, dashboards, groups, tasks::Board};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn dashboard_access_and_ownership_rules(db: PgPool) {
    let app = TestApp::new(db);
    let (owner_id, owner) = app.logged_in("owner@example.com", Role::Developer).await;
    let (member_id, member) = app.logged_in("member@example.com", Role::Developer).await;
    let (limited_id, limited) = app.logged_in("limited@example.com", Role::Developer).await;
    let (_, outsider) = app.logged_in("outsider@example.com", Role::Developer).await;
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    board.join(&admin, owner_id).await;
    board.join(&admin, member_id).await;
    groups::join_workspace(&admin, &board.workspace, limited_id).await;

    let private = dashboards::create(&owner, &board.workspace, "Mine", "private", None).await;
    let shared = dashboards::create(&owner, &board.workspace, "Shared", "workspace", None).await;
    let scoped = dashboards::create(
        &owner,
        &board.workspace,
        "Group",
        "group",
        Some(&board.group),
    )
    .await;

    for (client, private_status, shared_status, group_status) in [
        (&owner, 200, 200, 200),
        (&member, 404, 200, 200),
        (&limited, 404, 200, 404),
        (&outsider, 404, 404, 404),
        (&admin, 200, 200, 200),
    ] {
        client
            .get(&dashboards::dashboard(&private))
            .await
            .assert_status(private_status);
        client
            .get(&dashboards::dashboard(&shared))
            .await
            .assert_status(shared_status);
        client
            .get(&dashboards::dashboard(&scoped))
            .await
            .assert_status(group_status);
    }

    let visible = member
        .get(&dashboards::dashboards_of(&board.workspace))
        .await;
    visible.assert_status(200);
    let names: Vec<_> = visible
        .body
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Group", "Shared"]);
    let limited_list = limited
        .get(&dashboards::dashboards_of(&board.workspace))
        .await;
    assert_eq!(limited_list.body.as_array().unwrap().len(), 1);
    outsider
        .get(&dashboards::dashboards_of(&board.workspace))
        .await
        .assert_status(404);

    member
        .post(&dashboards::archive(&private), json!({}))
        .await
        .assert_status(404);
    member
        .delete(&dashboards::dashboard(&private))
        .await
        .assert_status(404);
    member
        .patch(&dashboards::dashboard(&shared), json!({ "name": "No" }))
        .await
        .assert_status(403);
    member
        .delete(&dashboards::dashboard(&shared))
        .await
        .assert_status(403);
    admin
        .patch(
            &dashboards::dashboard(&shared),
            json!({ "name": "Admin rename" }),
        )
        .await
        .assert_status(200);

    // Only group members (and admins) may share a dashboard with a group.
    let foreign_group = groups::create(&admin, &board.workspace, "Other").await;
    let refused = member
        .post(
            &dashboards::dashboards_of(&board.workspace),
            json!({ "name": "Not mine", "visibility": "group", "group_id": foreign_group }),
        )
        .await;
    refused.assert_status(422);
    assert_eq!(refused.error_code(), "validation_error");
    assert!(refused.body["error"]["fields"]["group_id"].is_string());

    dashboards::create(
        &member,
        &board.workspace,
        "Member group",
        "group",
        Some(&board.group),
    )
    .await;

    let group_without_id = member
        .post(
            &dashboards::dashboards_of(&board.workspace),
            json!({ "name": "No group", "visibility": "group", "group_id": null }),
        )
        .await;
    group_without_id.assert_status(422);
    assert!(group_without_id.body["error"]["fields"]["group_id"].is_string());
}
