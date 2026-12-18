//! Where a completed sprint's unfinished tasks go, and how it keeps its record.

mod common;

use common::{
    TestApp,
    sprints::{
        backlog_of, complete, create, create_active, put_in_sprint, sprint, sprint_activity,
        sprint_of, sprint_tasks, subtask_with_status,
    },
    statuses::{self, id_of},
    tasks::{Board, create as create_task, create_with, task},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn completing_moves_unfinished_tasks_with_their_subtasks_to_the_backlog(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (lead_id, _) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, lead_id).await;
    let workflow = statuses::list(&admin, &board.group).await;
    let done = id_of(&workflow, "Done").to_owned();
    let in_progress = id_of(&workflow, "In Progress").to_owned();
    let dropped = statuses::create(&admin, &board.group, "Dropped", "cancelled").await;
    let dropped = dropped["id"].as_str().unwrap();
    let id = create_active(&admin, &board.group, "Sprint 1", lead_id).await;

    let open = create_with(
        &admin,
        &board.group,
        json!({ "title": "Open", "status_id": in_progress }),
    )
    .await;
    let open = open["id"].as_str().unwrap();
    let finished_child = subtask_with_status(&admin, &board.group, open, &done).await;
    let finished = create_with(
        &admin,
        &board.group,
        json!({ "title": "Done", "status_id": done }),
    )
    .await;
    let finished = finished["id"].as_str().unwrap();
    let open_child = subtask_with_status(&admin, &board.group, finished, &in_progress).await;
    let cancelled = create_with(
        &admin,
        &board.group,
        json!({ "title": "No", "status_id": dropped }),
    )
    .await;
    let cancelled = cancelled["id"].as_str().unwrap();
    let archived = create_task(&admin, &board.group, "Archived").await;
    for root in [open, finished, cancelled, archived.as_str()] {
        put_in_sprint(&app.db, root, &id).await;
    }
    admin
        .post(&format!("{}/archive", task(&archived)), json!({}))
        .await
        .assert_status(200);
    assert_eq!(sprint_of(&admin, &finished_child).await, id.as_str());

    admin
        .post(&complete(&id), json!({}))
        .await
        .assert_status(200);

    // The unfinished task leaves with its (finished) subtask; finished,
    // cancelled and archived work stays, the unfinished subtask included.
    assert!(sprint_of(&admin, open).await.is_null());
    assert!(sprint_of(&admin, &finished_child).await.is_null());
    for stays in [finished, open_child.as_str(), cancelled, archived.as_str()] {
        assert_eq!(sprint_of(&admin, stays).await, id.as_str(), "{stays}");
    }
    let history = sprint_activity(&app.db).await;
    assert_eq!(history.len(), 2);
    assert_eq!(history[0], json!({ "from": id, "to": null }));
    assert_eq!(
        history[1],
        json!({ "from": id, "to": null, "with_parent": open })
    );
}

#[sqlx::test]
async fn completing_can_move_unfinished_tasks_into_another_open_sprint(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (lead_id, _) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, lead_id).await;
    let other_board = Board::new(&admin).await;
    other_board.join(&admin, lead_id).await;
    let current = create_active(&admin, &board.group, "Sprint 1", lead_id).await;
    let next = create(&admin, &board.group, "Sprint 2", lead_id).await;
    let finished = create_active(&admin, &board.group, "Sprint 0", lead_id).await;
    admin
        .post(&complete(&finished), json!({}))
        .await
        .assert_status(200);
    let foreign = create(&admin, &other_board.group, "Theirs", lead_id).await;
    let open = create_task(&admin, &board.group, "Open").await;
    put_in_sprint(&app.db, &open, &current).await;

    let unknown = uuid::Uuid::now_v7().to_string();
    for target in [
        current.as_str(),
        finished.as_str(),
        foreign.as_str(),
        unknown.as_str(),
    ] {
        let response = admin
            .post(&complete(&current), json!({ "move_to_sprint_id": target }))
            .await;
        response.assert_status(422);
        assert!(response.body["error"]["fields"]["move_to_sprint_id"].is_string());
    }
    assert_eq!(admin.get(&sprint(&current)).await.body["status"], "active");

    admin
        .post(&complete(&current), json!({ "move_to_sprint_id": next }))
        .await
        .assert_status(200);
    assert_eq!(sprint_of(&admin, &open).await, next.as_str());
}

#[sqlx::test]
async fn completed_sprints_take_no_new_work_and_keep_their_record(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (lead_id, _) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, lead_id).await;
    let workflow = statuses::list(&admin, &board.group).await;
    let done = id_of(&workflow, "Done").to_owned();
    let closed = create_active(&admin, &board.group, "Sprint 1", lead_id).await;
    let finished = create_with(
        &admin,
        &board.group,
        json!({ "title": "Done", "status_id": done }),
    )
    .await;
    let finished = finished["id"].as_str().unwrap();
    admin
        .post(&sprint_tasks(&closed), json!({ "task_ids": [finished] }))
        .await
        .assert_status(204);
    admin
        .post(&complete(&closed), json!({}))
        .await
        .assert_status(200);
    let backlog_task = create_task(&admin, &board.group, "Backlog").await;

    for attempt in [
        admin
            .post(
                &sprint_tasks(&closed),
                json!({ "task_ids": [backlog_task] }),
            )
            .await,
        admin
            .post(&backlog_of(&board.group), json!({ "task_ids": [finished] }))
            .await,
        admin
            .post(
                &format!("/api/v1/groups/{}/tasks", board.group),
                json!({ "title": "Late", "parent_task_id": finished }),
            )
            .await,
        admin
            .patch(&task(&backlog_task), json!({ "parent_task_id": finished }))
            .await,
        // Re-parenting a task of the completed sprint under a backlog task
        // would take it out of the sprint's record.
        admin
            .patch(&task(finished), json!({ "parent_task_id": backlog_task }))
            .await,
    ] {
        attempt.assert_status(409);
    }
    assert_eq!(sprint_of(&admin, finished).await, closed.as_str());
    assert!(sprint_of(&admin, &backlog_task).await.is_null());
}
