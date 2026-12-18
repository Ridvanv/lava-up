//! Who can see and manage which groups: workspace access first, then group
//! membership; `groups.manage` for changes.

mod common;

use common::{
    TestApp,
    groups::{create, group, group_member, groups_of, join_group, join_workspace},
    workspaces::{self, names},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn only_group_members_and_admins_see_a_group(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (member_id, member) = app.logged_in("member@example.com", Role::Developer).await;
    let (colleague_id, colleague) = app
        .logged_in("colleague@example.com", Role::Developer)
        .await;
    let (_, outsider) = app.logged_in("outsider@example.com", Role::Developer).await;
    let workspace = workspaces::create(&admin, "Engineering").await;
    join_workspace(&admin, &workspace, member_id).await;
    join_workspace(&admin, &workspace, colleague_id).await;
    let backend = create(&admin, &workspace, "Backend").await;
    create(&admin, &workspace, "Design").await;
    join_group(&admin, &backend, member_id).await;

    // A group member sees only their groups in the overview.
    let overview = member.get(&groups_of(&workspace)).await;
    overview.assert_status(200);
    assert_eq!(names(&overview.body), ["Backend"]);
    assert_eq!(overview.body["items"][0]["member_count"], 1);
    member.get(&group(&backend)).await.assert_status(200);
    member
        .get(&format!("{}/members", group(&backend)))
        .await
        .assert_status(200);

    // A workspace member outside the group: empty overview, group is 404.
    assert!(names(&colleague.get(&groups_of(&workspace)).await.body).is_empty());
    colleague.get(&group(&backend)).await.assert_status(404);
    colleague
        .get(&format!("{}/members", group(&backend)))
        .await
        .assert_status(404);

    // Not in the workspace at all: the workspace itself is 404.
    outsider
        .get(&groups_of(&workspace))
        .await
        .assert_status(404);
    outsider.get(&group(&backend)).await.assert_status(404);

    // Admins see every group.
    assert_eq!(
        names(&admin.get(&groups_of(&workspace)).await.body),
        ["Backend", "Design"]
    );
}

#[sqlx::test]
async fn project_managers_manage_groups_in_their_own_workspaces(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (manager_id, manager) = app.logged_in("pm@example.com", Role::ProjectManager).await;
    let developer_id = app.create_user("dev@example.com", Role::Developer).await;
    let engineering = workspaces::create(&admin, "Engineering").await;
    let marketing = workspaces::create(&admin, "Marketing").await;
    join_workspace(&admin, &engineering, manager_id).await;
    join_workspace(&admin, &engineering, developer_id).await;

    // The creator becomes the first member, so they keep access.
    let created = manager
        .post(
            &groups_of(&engineering),
            json!({ "name": "Backend", "key": "BE" }),
        )
        .await;
    created.assert_status(201);
    assert_eq!(created.body["member_count"], 1);
    let backend = created.body["id"].as_str().unwrap().to_owned();
    join_group(&manager, &backend, developer_id).await;
    manager
        .patch(&group(&backend), json!({ "description": "API team" }))
        .await
        .assert_status(200);

    // Not their workspace, and not their group: both look like they don't exist.
    manager
        .post(
            &groups_of(&marketing),
            json!({ "name": "Growth", "key": "GR" }),
        )
        .await
        .assert_status(404);
    let design = create(&admin, &engineering, "Design").await;
    manager
        .patch(&group(&design), json!({ "name": "Renamed" }))
        .await
        .assert_status(404);
    manager
        .put(&group_member(&design, developer_id), json!({}))
        .await
        .assert_status(404);
}

#[sqlx::test]
async fn roles_without_groups_manage_cannot_change_groups(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let workspace = workspaces::create(&admin, "Engineering").await;
    let backend = create(&admin, &workspace, "Backend").await;

    for (email, role) in [
        ("owner@example.com", Role::ProductOwner),
        ("dev@example.com", Role::Developer),
    ] {
        let (user_id, client) = app.logged_in(email, role).await;
        join_workspace(&admin, &workspace, user_id).await;
        join_group(&admin, &backend, user_id).await;

        let attempts = [
            client
                .post(
                    &groups_of(&workspace),
                    json!({ "name": "Mine", "key": "MI" }),
                )
                .await,
            client
                .patch(&group(&backend), json!({ "name": "Mine" }))
                .await,
            client
                .post(&format!("{}/archive", group(&backend)), json!({}))
                .await,
            client
                .put(&group_member(&backend, user_id), json!({}))
                .await,
            client.delete(&group_member(&backend, user_id)).await,
        ];
        for attempt in attempts {
            attempt.assert_status(403);
        }
        client.get(&group(&backend)).await.assert_status(200);
    }
}

#[sqlx::test]
async fn archiving_a_workspace_hides_its_groups_and_freezes_them(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (member_id, member) = app.logged_in("member@example.com", Role::Developer).await;
    let workspace = workspaces::create(&admin, "Engineering").await;
    join_workspace(&admin, &workspace, member_id).await;
    let backend = create(&admin, &workspace, "Backend").await;
    join_group(&admin, &backend, member_id).await;

    admin
        .post(
            &format!("/api/v1/workspaces/{workspace}/archive"),
            json!({}),
        )
        .await
        .assert_status(200);
    member.get(&group(&backend)).await.assert_status(404);
    member.get(&groups_of(&workspace)).await.assert_status(404);

    // Admins still see the groups, but cannot change them.
    admin.get(&group(&backend)).await.assert_status(200);
    let attempts = [
        admin
            .post(
                &groups_of(&workspace),
                json!({ "name": "New", "key": "NE" }),
            )
            .await,
        admin
            .patch(&group(&backend), json!({ "name": "New" }))
            .await,
        admin
            .post(&format!("{}/archive", group(&backend)), json!({}))
            .await,
        admin.delete(&group_member(&backend, member_id)).await,
    ];
    for attempt in attempts {
        attempt.assert_status(409);
    }
}
