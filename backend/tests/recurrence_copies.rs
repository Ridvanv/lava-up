//! Recurring tasks: what an occurrence copies, and what it resets.

mod common;

use common::{
    TestApp,
    recurrence::{completed_status, recurrence_of, run_jobs, series_of, set_status},
    sprints::{complete, create_active, put_in_sprint},
    tasks::{Board, create_with, id as task_id_of, task},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn copies_keep_subtasks_checklists_and_fields_but_reset_progress(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let parent = create_with(
        &admin,
        &board.group,
        json!({ "title": "Release", "due_date": "2026-11-04" }),
    )
    .await;
    let parent_id = task_id_of(&parent);
    create_with(
        &admin,
        &board.group,
        json!({ "title": "Notes", "parent_task_id": parent_id, "due_date": "2026-11-05" }),
    )
    .await;
    let checklist = admin
        .post(
            &common::checklists::checklists_of(&parent_id),
            json!({ "name": "Steps" }),
        )
        .await;
    let checklist_id = common::checklists::str_id(&checklist.body);
    admin
        .post(
            &common::checklists::items_of(&checklist_id),
            json!({ "text": "Tag" }),
        )
        .await
        .assert_status(201);
    let listed = admin
        .get(&common::checklists::checklists_of(&parent_id))
        .await;
    let item_id = listed.body["items"][0]["items"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    admin
        .patch(&common::checklists::item(&item_id), json!({ "done": true }))
        .await
        .assert_status(200);

    admin
        .put(
            &recurrence_of(&parent_id),
            json!({ "mode": "on_complete", "unit": "week", "every": 1, "weekdays": [1], "copy_subtasks": true }),
        )
        .await
        .assert_status(201);
    let done = completed_status(&admin, &board.group).await;
    set_status(&admin, &parent_id, &done).await;
    run_jobs(&app).await;

    let next_id = series_of(&admin, &parent_id).await["latest_task_id"]
        .as_str()
        .unwrap()
        .to_owned();
    let subtasks = admin
        .get(&format!("/api/v1/tasks/{next_id}/subtasks"))
        .await;
    let subtask_list = subtasks.body["items"].as_array().unwrap();
    assert_eq!(subtask_list.len(), 1);
    assert_eq!(subtask_list[0]["title"], "Notes");
    assert_eq!(
        admin.get(&task(&next_id)).await.body["due_date"],
        "2026-11-09"
    );
    assert_eq!(subtask_list[0]["due_date"], "2026-11-10");

    let copied = admin
        .get(&common::checklists::checklists_of(&next_id))
        .await;
    let lists = copied.body["items"].as_array().unwrap();
    assert_eq!(lists.len(), 1);
    assert_eq!(lists[0]["name"], "Steps");
    let items = lists[0]["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["text"], "Tag");
    assert_eq!(items[0]["done"], false);
}

#[sqlx::test]
async fn occurrences_follow_their_sprint_while_it_is_open_and_leave_a_completed_one(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (lead_id, _) = app.logged_in("lead@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, lead_id).await;
    let sprint = create_active(&admin, &board.group, "Sprint 1", lead_id).await;
    let first = create_with(
        &admin,
        &board.group,
        json!({ "title": "Report", "due_date": "2026-11-04" }),
    )
    .await;
    let first_id = task_id_of(&first);
    put_in_sprint(&app.db, &first_id, &sprint).await;
    admin
        .put(
            &recurrence_of(&first_id),
            json!({ "mode": "on_complete", "unit": "day", "every": 7 }),
        )
        .await
        .assert_status(201);

    // While the sprint is active, the next occurrence is planned in it.
    let done = completed_status(&admin, &board.group).await;
    set_status(&admin, &first_id, &done).await;
    run_jobs(&app).await;
    let second_id = series_of(&admin, &first_id).await["latest_task_id"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(
        admin.get(&task(&second_id)).await.body["sprint_id"],
        sprint.as_str()
    );

    // Completing the sprint moves unfinished work to the backlog, so the next
    // occurrence goes there too.
    admin
        .post(&complete(&sprint), json!({ "move_to_sprint_id": null }))
        .await
        .assert_status(200);
    assert!(admin.get(&task(&second_id)).await.body["sprint_id"].is_null());
    set_status(&admin, &second_id, &done).await;
    run_jobs(&app).await;
    let third_id = series_of(&admin, &first_id).await["latest_task_id"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(series_of(&admin, &first_id).await["occurrences"], 3);
    assert!(admin.get(&task(&third_id)).await.body["sprint_id"].is_null());
}
