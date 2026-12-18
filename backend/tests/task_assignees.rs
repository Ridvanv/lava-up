//! Assignees, "my tasks" across groups, activity, and concurrent numbering.

mod common;

use common::{
    TestApp,
    tasks::{Board, MY_TASKS, all_titles, assignee, create, task, tasks_of},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn only_group_members_can_be_assigned_and_leaving_unassigns(db: PgPool) {
    let app = TestApp::new(db);
    let (admin_id, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let ana = app.create_user("ana@example.com", Role::Developer).await;
    let bo = app.create_user("bo@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, ana).await;
    board.join(&admin, bo).await;
    let id = create(&admin, &board.group, "Pair on it").await;

    for user in [ana, bo, ana] {
        admin
            .put(&assignee(&id, user), json!({}))
            .await
            .assert_status(200);
    }
    let assigned = admin.get(&task(&id)).await;
    assert_eq!(assigned.body["assignees"].as_array().unwrap().len(), 2);

    // Admins see the group, but only members can be assigned.
    let outsider = admin.put(&assignee(&id, admin_id), json!({})).await;
    outsider.assert_status(409);
    assert_eq!(outsider.error_code(), "conflict");
    admin
        .put(&assignee(&id, uuid::Uuid::now_v7()), json!({}))
        .await
        .assert_status(404);

    let removed = admin.delete(&assignee(&id, bo)).await;
    removed.assert_status(200);
    assert_eq!(removed.body["assignees"][0]["user_id"], ana.to_string());
    admin.delete(&assignee(&id, bo)).await.assert_status(404);

    // Leaving the group removes the assignment.
    admin
        .delete(&format!("/api/v1/groups/{}/members/{ana}", board.group))
        .await
        .assert_status(204);
    assert_eq!(admin.get(&task(&id)).await.body["assignees"], json!([]));

    let activity: Vec<String> = sqlx::query_scalar(
        "SELECT kind::text FROM tasks.task_activity WHERE task_id = $1 ORDER BY id",
    )
    .bind(uuid::Uuid::parse_str(&id).unwrap())
    .fetch_all(&app.db)
    .await
    .unwrap();
    assert_eq!(
        activity,
        [
            "created",
            "assignee_added",
            "assignee_added",
            "assignee_removed"
        ]
    );
}

#[sqlx::test]
async fn my_tasks_span_every_group_the_caller_belongs_to(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let web = Board::new(&admin).await;
    let ops = Board::new(&admin).await;
    web.join(&admin, developer_id).await;
    ops.join(&admin, developer_id).await;
    let assign = |id: String| {
        let admin = &admin;
        async move {
            admin
                .put(&assignee(&id, developer_id), json!({}))
                .await
                .assert_status(200);
            id
        }
    };
    let later = assign(create(&admin, &web.group, "Later").await).await;
    admin
        .patch(&task(&later), json!({ "due_date": "2026-12-20" }))
        .await
        .assert_status(200);
    let soon = assign(create(&admin, &ops.group, "Soon").await).await;
    admin
        .patch(
            &task(&soon),
            json!({ "due_date": "2026-11-21", "priority": "high" }),
        )
        .await
        .assert_status(200);
    assign(create(&admin, &web.group, "Someday").await).await;
    create(&admin, &web.group, "Not mine").await;

    // Default order: due date, undated last.
    assert_eq!(
        all_titles(&developer, MY_TASKS, 1).await,
        ["Soon", "Later", "Someday"]
    );
    let urgent = format!("{MY_TASKS}?priority=high");
    assert_eq!(all_titles(&developer, &urgent, 10).await, ["Soon"]);

    // Tasks of an archived group drop out.
    admin
        .post(&format!("/api/v1/groups/{}/archive", ops.group), json!({}))
        .await
        .assert_status(200);
    assert_eq!(
        all_titles(&developer, MY_TASKS, 10).await,
        ["Later", "Someday"]
    );
    developer
        .get(&format!("{MY_TASKS}?assignee_id={developer_id}"))
        .await
        .assert_status(400);
}

#[sqlx::test]
async fn concurrent_creates_get_distinct_numbers(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let path = tasks_of(&board.group);

    let (first, second, third) = tokio::join!(
        admin.post(&path, json!({ "title": "One" })),
        admin.post(&path, json!({ "title": "Two" })),
        admin.post(&path, json!({ "title": "Three" })),
    );
    let mut keys: Vec<String> = [first, second, third]
        .iter()
        .map(|response| {
            response.assert_status(201);
            response.body["key"].as_str().unwrap().to_owned()
        })
        .collect();
    keys.sort();
    assert_eq!(keys, ["WEB-1", "WEB-2", "WEB-3"]);
}
