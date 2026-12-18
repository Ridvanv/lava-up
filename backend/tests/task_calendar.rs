//! Calendar and timeline queries: tasks whose dates overlap a window.

mod common;

use common::{
    TestApp,
    tasks::{Board, MY_TASKS, assignee, create_with, tasks_of, titles},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn windows_list_tasks_whose_dates_overlap_them(db: PgPool) {
    let app = TestApp::new(db);
    let (admin_id, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    board.join(&admin, admin_id).await;
    for (title, start, due) in [
        ("Spans in", Some("2026-11-25"), Some("2026-12-03")),
        ("Inside", Some("2026-12-02"), Some("2026-12-04")),
        ("Due only", None, Some("2026-12-05")),
        ("Start only", Some("2026-12-07"), None),
        ("Before", Some("2026-11-01"), Some("2026-11-30")),
        ("After", Some("2026-12-08"), Some("2026-12-09")),
    ] {
        create_with(
            &admin,
            &board.group,
            json!({ "title": title, "start_date": start, "due_date": due }),
        )
        .await;
    }
    create_with(&admin, &board.group, json!({ "title": "Undated" })).await;

    let window = "window_from=2026-12-01&window_to=2026-12-07&sort=start_date";
    let response = admin
        .get(&format!("{}?{window}", tasks_of(&board.group)))
        .await;
    response.assert_status(200);
    assert_eq!(
        titles(&response.body),
        ["Spans in", "Inside", "Start only", "Due only"]
    );

    // "My tasks" takes the same window.
    let inside = create_with(
        &admin,
        &board.group,
        json!({ "title": "Mine", "due_date": "2026-12-01" }),
    )
    .await;
    admin
        .put(
            &assignee(inside["id"].as_str().unwrap(), admin_id),
            json!({}),
        )
        .await
        .assert_status(200);
    let mine = admin.get(&format!("{MY_TASKS}?{window}")).await;
    assert_eq!(titles(&mine.body), ["Mine"]);

    for invalid in [
        "window_from=2026-12-01",
        "window_from=2026-12-07&window_to=2026-12-01",
    ] {
        let response = admin
            .get(&format!("{}?{invalid}", tasks_of(&board.group)))
            .await;
        response.assert_status(422);
        assert!(response.body["error"]["fields"]["window_to"].is_string());
    }
}
