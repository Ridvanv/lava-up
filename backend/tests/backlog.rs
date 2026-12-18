//! The backlog: a filtered, ordered, searchable view over a group's tasks.

mod common;

use common::{
    TestApp, epics,
    sprints::{create as create_sprint, sprint_tasks},
    tasks::{Board, create, create_with, task, tasks_of, titles},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn the_backlog_lists_unplanned_top_level_tasks_in_manual_order(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (lead_id, _) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, lead_id).await;
    let first = create(&admin, &board.group, "First").await;
    let planned = create(&admin, &board.group, "Planned").await;
    let second = create(&admin, &board.group, "Second").await;
    let third = create(&admin, &board.group, "Third").await;
    create_with(
        &admin,
        &board.group,
        json!({ "title": "Child", "parent_task_id": first }),
    )
    .await;
    let sprint = create_sprint(&admin, &board.group, "Sprint 1", lead_id).await;
    admin
        .post(&sprint_tasks(&sprint), json!({ "task_ids": [planned] }))
        .await
        .assert_status(204);

    let backlog = format!("{}?backlog=true&top_level=true", tasks_of(&board.group));
    assert_eq!(
        titles(&admin.get(&backlog).await.body),
        ["First", "Second", "Third"]
    );

    // Reordering uses the task position endpoint; the backlog keeps the order.
    admin
        .put(
            &format!("{}/position", task(&third)),
            json!({ "after_id": first }),
        )
        .await
        .assert_status(200);
    admin
        .put(&format!("{}/position", task(&second)), json!({}))
        .await
        .assert_status(200);
    assert_eq!(
        titles(&admin.get(&backlog).await.body),
        ["Second", "First", "Third"]
    );

    let in_sprint = format!("{}?sprint_id={sprint}", tasks_of(&board.group));
    assert_eq!(titles(&admin.get(&in_sprint).await.body), ["Planned"]);
    let both = format!("{}?backlog=true&sprint_id={sprint}", tasks_of(&board.group));
    let response = admin.get(&both).await;
    response.assert_status(422);
    assert!(response.body["error"]["fields"]["backlog"].is_string());
}

#[sqlx::test]
async fn the_backlog_is_searchable_and_filterable(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let login = create_with(
        &admin,
        &board.group,
        json!({ "title": "Fix LOGIN redirect", "priority": "high" }),
    )
    .await;
    create_with(
        &admin,
        &board.group,
        json!({ "title": "100% coverage", "priority": "low" }),
    )
    .await;
    create(&admin, &board.group, "Signup form").await;
    let epic = epics::create(&admin, &board.group, "Accounts").await;
    epics::set(&admin, login["id"].as_str().unwrap(), Some(&epic)).await;

    let search = |query: &str| format!("{}?backlog=true&{query}", tasks_of(&board.group));
    let found = |query: &str| {
        let path = search(query);
        let admin = &admin;
        async move { titles(&admin.get(&path).await.body) }
    };
    // Title (any case), task key, and plain text: `%` is not a wildcard.
    assert_eq!(found("q=login").await, ["Fix LOGIN redirect"]);
    let key = login["key"].as_str().unwrap().to_lowercase();
    assert_eq!(found(&format!("q={key}")).await, ["Fix LOGIN redirect"]);
    assert_eq!(found("q=%25").await, ["100% coverage"]);
    assert_eq!(found("q=nothing").await, Vec::<String>::new());
    // Filters combine with search: priority and epic.
    assert_eq!(found("priority=low").await, ["100% coverage"]);
    assert_eq!(
        found(&format!("epic_id={epic}")).await,
        ["Fix LOGIN redirect"]
    );
    admin
        .get(&search(&format!("q={}", "x".repeat(201))))
        .await
        .assert_status(422);
}
