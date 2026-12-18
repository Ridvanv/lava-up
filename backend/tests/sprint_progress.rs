//! Sprint progress from status categories and story points, and the
//! completion summary.

mod common;

use common::{
    TestApp,
    sprints::{complete, create, create_active, sprint, sprint_tasks},
    statuses::{self, id_of},
    tasks::{Board, create_with, task},
};
use lava_up::users::model::Role;
use serde_json::{Value, json};
use sqlx::PgPool;

fn counts(not_started: i64, active: i64, completed: i64, cancelled: i64, percent: Value) -> Value {
    json!({ "not_started": not_started, "active": active, "completed": completed,
            "cancelled": cancelled, "percent": percent })
}

#[sqlx::test]
async fn sprint_progress_sums_every_task_and_completion_records_the_result(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (lead_id, _) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, lead_id).await;
    let workflow = statuses::list(&admin, &board.group).await;
    let done = id_of(&workflow, "Done").to_owned();
    let doing = id_of(&workflow, "In Progress").to_owned();
    let dropped = statuses::create(&admin, &board.group, "Dropped", "cancelled").await;
    let id = create_active(&admin, &board.group, "Sprint 1", lead_id).await;
    let next = create(&admin, &board.group, "Sprint 2", lead_id).await;

    let new_task = |title: &str, status: &str, points: i64| json!({ "title": title, "status_id": status, "story_points": points });
    let finished = create_with(&admin, &board.group, new_task("Login", &done, 5)).await;
    let finished = finished["id"].as_str().unwrap();
    let mut open_child = new_task("Meter", &doing, 3);
    open_child["parent_task_id"] = json!(finished);
    create_with(&admin, &board.group, open_child).await;
    let open = create_with(&admin, &board.group, new_task("Signup", &doing, 8)).await;
    let open = open["id"].as_str().unwrap();
    let mut done_child = new_task("Form", &done, 2);
    done_child["parent_task_id"] = json!(open);
    create_with(&admin, &board.group, done_child).await;
    let cancelled = create_with(
        &admin,
        &board.group,
        new_task("Captcha", dropped["id"].as_str().unwrap(), 13),
    )
    .await;
    let cancelled = cancelled["id"].as_str().unwrap();
    admin
        .post(
            &sprint_tasks(&id),
            json!({ "task_ids": [finished, open, cancelled] }),
        )
        .await
        .assert_status(204);

    // Every task counts, subtasks included (sum every task).
    let progress = &admin.get(&sprint(&id)).await.body["progress"];
    assert_eq!(progress["tasks"], counts(0, 2, 2, 1, json!(50)));
    assert_eq!(progress["points"], counts(0, 11, 7, 13, json!(38)));

    let completed = admin
        .post(&complete(&id), json!({ "move_to_sprint_id": next }))
        .await;
    completed.assert_status(200);
    let expected = json!({
        "total_tasks": 5, "completed_tasks": 1, "cancelled_tasks": 1,
        "total_points": 31, "completed_points": 5,
        "moved_tasks": 2, "moved_points": 10, "moved_to_sprint_id": next,
    });
    assert_eq!(completed.body["completion"], expected);
    // The finished subtask of the moved task moved with it, so it counts as
    // moved, not completed. What stays: the finished task with its open
    // subtask, and the cancelled one.
    assert_eq!(
        completed.body["progress"]["tasks"],
        counts(0, 1, 1, 1, json!(50))
    );
    assert!(admin.get(&sprint(&next)).await.body["completion"].is_null());
    assert_eq!(
        admin.get(&task(open)).await.body["sprint_id"],
        next.as_str()
    );
}

/// Regression: a finished subtask under an unfinished task moves with it and
/// must count once (as moved), not also as completed.
#[sqlx::test]
async fn finished_subtasks_that_move_with_their_parent_count_once(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (lead_id, _) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, lead_id).await;
    let workflow = statuses::list(&admin, &board.group).await;
    let done = id_of(&workflow, "Done").to_owned();
    let id = create_active(&admin, &board.group, "Sprint 1", lead_id).await;
    let open = create_with(
        &admin,
        &board.group,
        json!({ "title": "Open", "story_points": 3 }),
    )
    .await;
    let open = open["id"].as_str().unwrap();
    let body =
        json!({ "title": "Done", "parent_task_id": open, "status_id": done, "story_points": 2 });
    create_with(&admin, &board.group, body).await;
    admin
        .post(&sprint_tasks(&id), json!({ "task_ids": [open] }))
        .await
        .assert_status(204);

    let completed = admin.post(&complete(&id), json!({})).await;
    completed.assert_status(200);
    let summary = &completed.body["completion"];
    assert_eq!(summary["total_tasks"], 2);
    assert_eq!(summary["completed_tasks"], 0);
    assert_eq!(summary["moved_tasks"], 2);
    assert_eq!(summary["moved_points"], 5);
}
