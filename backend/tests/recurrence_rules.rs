//! Recurring tasks: who may set and stop a rule, and what a valid rule is.

mod common;

use common::{
    TestApp,
    recurrence::recurrence_of,
    tasks::{Board, create_with, id as task_id_of, task},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn only_editors_set_rules_and_the_rule_is_checked(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let (_, outsider) = app.logged_in("outsider@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;
    let dated = create_with(
        &admin,
        &board.group,
        json!({ "title": "Dated", "due_date": "2026-11-04" }),
    )
    .await;
    let dated_id = task_id_of(&dated);
    let undated = create_with(&admin, &board.group, json!({ "title": "Undated" })).await;
    let undated_id = task_id_of(&undated);
    let rule = json!({ "mode": "on_complete", "unit": "month", "every": 1, "month_day": 15 });

    // Members who are not assigned cannot set a rule; outsiders see no task.
    developer
        .put(&recurrence_of(&dated_id), rule.clone())
        .await
        .assert_status(403);
    outsider
        .put(&recurrence_of(&dated_id), rule.clone())
        .await
        .assert_status(404);
    outsider
        .get(&recurrence_of(&dated_id))
        .await
        .assert_status(404);

    // A rule follows a date, so the task needs one.
    admin
        .put(&recurrence_of(&undated_id), rule.clone())
        .await
        .assert_status(422);
    let sub = create_with(
        &admin,
        &board.group,
        json!({ "title": "Sub", "parent_task_id": dated_id }),
    )
    .await;
    admin
        .put(&recurrence_of(&task_id_of(&sub)), rule.clone())
        .await
        .assert_status(409);

    // Invalid rules are refused with the field at fault.
    let weekly_without_days = admin
        .put(
            &recurrence_of(&dated_id),
            json!({ "mode": "on_complete", "unit": "week", "every": 1 }),
        )
        .await;
    weekly_without_days.assert_status(422);
    assert!(weekly_without_days.body["error"]["fields"]["weekdays"].is_string());
    admin
        .put(
            &recurrence_of(&dated_id),
            json!({ "mode": "on_complete", "unit": "day", "every": 0 }),
        )
        .await
        .assert_status(422);
    admin
        .put(
            &recurrence_of(&dated_id),
            json!({ "mode": "on_complete", "unit": "day", "every": 1, "ends_on": "2026-01-01" }),
        )
        .await
        .assert_status(422);

    // A member who is assigned may set the rule; stopping it leaves the tasks as they are.
    common::tasks::assignee_add(&admin, &dated_id, developer_id).await;
    developer
        .put(&recurrence_of(&dated_id), rule)
        .await
        .assert_status(201);
    developer
        .delete(&recurrence_of(&dated_id))
        .await
        .assert_status(204);
    assert!(developer.get(&recurrence_of(&dated_id)).await.body["stopped"] == true);
    admin.get(&task(&dated_id)).await.assert_status(200);
}
