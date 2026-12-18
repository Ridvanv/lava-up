//! Recurring tasks: occurrences created on completion and on schedule, their dates, and ends.

mod common;

use common::{
    TestApp,
    recurrence::{
        completed_status, day_from_today, make_jobs_due, recurrence_of, run_jobs, series_of,
        set_status,
    },
    tasks::{Board, create_with, id as task_id_of, task, tasks_of},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

/// Titles of every task in the group, the new occurrences included.
async fn titles_in(client: &common::Client, group_id: &str) -> Vec<String> {
    let list = client.get(&tasks_of(group_id)).await;
    list.body["items"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|task| task["title"].as_str().map(str::to_owned))
        .collect()
}

#[sqlx::test]
async fn completing_an_occurrence_creates_the_next_one_by_the_rule(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, _) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;
    let first = create_with(
        &admin,
        &board.group,
        json!({ "title": "Weekly report", "due_date": "2026-11-04" }),
    )
    .await;
    let first_id = task_id_of(&first);
    common::tasks::assignee_add(&admin, &first_id, developer_id).await;

    let set = admin
        .put(
            &recurrence_of(&first_id),
            json!({ "mode": "on_complete", "unit": "day", "every": 7 }),
        )
        .await;
    set.assert_status(201);
    assert_eq!(set.body["occurrences"], 1);
    assert_eq!(set.body["next_occurrence_on"], "2026-11-11");
    assert_eq!(set.body["stopped"], false);

    // Completing the occurrence queues the next one; the worker creates it.
    let done = completed_status(&admin, &board.group).await;
    set_status(&admin, &first_id, &done).await;
    assert_eq!(titles_in(&admin, &board.group).await.len(), 1);
    run_jobs(&app).await;

    let titles = titles_in(&admin, &board.group).await;
    assert_eq!(
        titles
            .iter()
            .filter(|title| *title == "Weekly report")
            .count(),
        2
    );
    let series = series_of(&admin, &first_id).await;
    assert_eq!(series["occurrences"], 2);
    assert_eq!(series["next_occurrence_on"], "2026-11-18");
    let next_id = series["latest_task_id"].as_str().unwrap().to_owned();
    assert_ne!(next_id, first_id);

    // The copy starts over: its dates moved by the rule, its status is the
    // default, and its assignee carried over.
    let copy = admin.get(&task(&next_id)).await.body;
    assert_eq!(copy["due_date"], "2026-11-11");
    assert_ne!(copy["status_id"], done.as_str());
    let copy_assignees = copy["assignees"].as_array().unwrap();
    assert!(
        copy_assignees
            .iter()
            .any(|user| user["user_id"] == developer_id.to_string())
    );

    // Completing the same occurrence again, or running the worker again,
    // does not create a second next occurrence.
    set_status(&admin, &first_id, &done).await;
    run_jobs(&app).await;
    assert_eq!(series_of(&admin, &first_id).await["occurrences"], 2);
    assert_eq!(titles_in(&admin, &board.group).await.len(), 2);
}

#[sqlx::test]
async fn on_schedule_occurrences_appear_on_their_dates_and_end_with_the_rule(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let anchor = day_from_today(1);
    let first = create_with(
        &admin,
        &board.group,
        json!({ "title": "Standup", "due_date": anchor }),
    )
    .await;
    let first_id = task_id_of(&first);

    let set = admin
        .put(
            &recurrence_of(&first_id),
            json!({ "mode": "on_schedule", "unit": "day", "every": 1, "max_occurrences": 3 }),
        )
        .await;
    set.assert_status(201);
    assert_eq!(set.body["next_occurrence_on"], day_from_today(2));

    // The next occurrence waits for its date: nothing is due yet.
    run_jobs(&app).await;
    assert_eq!(series_of(&admin, &first_id).await["occurrences"], 1);

    // When the dates come, each occurrence is created, and the rule's count ends the series.
    make_jobs_due(&app).await;
    run_jobs(&app).await;
    assert_eq!(series_of(&admin, &first_id).await["occurrences"], 2);
    make_jobs_due(&app).await;
    run_jobs(&app).await;
    let series = series_of(&admin, &first_id).await;
    assert_eq!(series["occurrences"], 3);
    assert!(series["next_occurrence_on"].is_null());
    assert_eq!(titles_in(&admin, &board.group).await.len(), 3);
}

#[sqlx::test]
async fn skipped_dates_are_not_caught_up_one_by_one(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    // An old start date: a daily schedule must not create the ten days in between.
    let first = create_with(
        &admin,
        &board.group,
        json!({ "title": "Old", "start_date": day_from_today(-10) }),
    )
    .await;
    let first_id = task_id_of(&first);
    admin
        .put(
            &recurrence_of(&first_id),
            json!({ "mode": "on_schedule", "unit": "day", "every": 1 }),
        )
        .await
        .assert_status(201);

    run_jobs(&app).await;
    assert_eq!(series_of(&admin, &first_id).await["occurrences"], 2);
}
