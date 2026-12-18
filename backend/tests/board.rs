//! The board: one column per status, with totals, cards and progress.

mod common;

use common::{
    TestApp,
    board::{board_of, columns},
    sprints::{create as create_sprint, sprint_tasks},
    statuses::{self, id_of},
    tasks::{Board, create_with, task, tasks_of},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn boards_show_every_status_column_with_totals_and_progress(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (lead_id, _) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, lead_id).await;
    let workflow = statuses::list(&admin, &board.group).await;
    let done = id_of(&workflow, "Done").to_owned();
    let card = |title: &str, points: i64| json!({ "title": title, "story_points": points });
    let first = create_with(&admin, &board.group, card("First", 3)).await;
    create_with(&admin, &board.group, card("Second", 5)).await;
    let shipped = create_with(
        &admin,
        &board.group,
        json!({ "title": "Shipped", "status_id": done, "story_points": 8 }),
    )
    .await;
    let child = json!({ "title": "Child", "parent_task_id": first["id"], "story_points": 1 });
    create_with(&admin, &board.group, child).await;

    let response = admin.get(&board_of(&board.group)).await;
    response.assert_status(200);
    let expected = vec![
        (
            "To Do".to_owned(),
            2,
            8,
            vec!["First".to_owned(), "Second".to_owned()],
        ),
        ("In Progress".to_owned(), 0, 0, vec![]),
        ("In Review".to_owned(), 0, 0, vec![]),
        ("Done".to_owned(), 1, 8, vec!["Shipped".to_owned()]),
    ];
    assert_eq!(columns(&response.body), expected);
    assert_eq!(response.body["progress"]["tasks"]["percent"], 33);
    assert_eq!(response.body["progress"]["points"]["completed"], 8);

    // Subtasks as cards on request; the sprint board is the sprint filter.
    let with_subtasks = admin
        .get(&format!("{}?include_subtasks=true", board_of(&board.group)))
        .await;
    assert_eq!(columns(&with_subtasks.body)[0].1, 3);
    let sprint = create_sprint(&admin, &board.group, "Sprint 1", lead_id).await;
    admin
        .post(
            &sprint_tasks(&sprint),
            json!({ "task_ids": [shipped["id"]] }),
        )
        .await
        .assert_status(204);
    let sprint_board = admin
        .get(&format!("{}?sprint_id={sprint}", board_of(&board.group)))
        .await;
    let counts: Vec<i64> = columns(&sprint_board.body)
        .iter()
        .map(|column| column.1)
        .collect();
    assert_eq!(counts, [0, 0, 0, 1]);
    let backlog_board = admin
        .get(&format!("{}?backlog=true", board_of(&board.group)))
        .await;
    assert_eq!(columns(&backlog_board.body)[3].1, 0);
    admin
        .get(&format!(
            "{}?backlog=true&sprint_id={sprint}",
            board_of(&board.group)
        ))
        .await
        .assert_status(422);
}

#[sqlx::test]
async fn columns_page_through_the_task_list_and_keep_archived_statuses(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (_, stranger) = app.logged_in("pm@example.com", Role::ProjectManager).await;
    let board = Board::new(&admin).await;
    for title in ["One", "Two", "Three"] {
        create_with(&admin, &board.group, json!({ "title": title })).await;
    }
    let blocked = statuses::create(&admin, &board.group, "Blocked", "active").await;
    let blocked_id = blocked["id"].as_str().unwrap();
    let stuck = create_with(
        &admin,
        &board.group,
        json!({ "title": "Stuck", "status_id": blocked_id }),
    )
    .await;
    admin
        .post(&format!("/api/v1/statuses/{blocked_id}/archive"), json!({}))
        .await
        .assert_status(200);

    let response = admin
        .get(&format!("{}?limit=2", board_of(&board.group)))
        .await;
    let to_do = &response.body["columns"][0];
    assert_eq!(to_do["task_count"], 3);
    assert_eq!(to_do["items"].as_array().unwrap().len(), 2);
    let cursor = to_do["next_cursor"].as_str().unwrap();
    let status_id = to_do["status"]["id"].as_str().unwrap();
    let rest = admin
        .get(&format!(
            "{}?status_id={status_id}&top_level=true&sort=position&limit=2&cursor={cursor}",
            tasks_of(&board.group)
        ))
        .await;
    assert_eq!(rest.body["items"][0]["title"], "Three");

    // A task still in an archived status keeps its column, at the end.
    let last = columns(&response.body).pop().unwrap();
    assert_eq!((last.0.as_str(), last.1), ("Blocked", 1));
    admin
        .post(
            &format!("{}/archive", task(stuck["id"].as_str().unwrap())),
            json!({}),
        )
        .await
        .assert_status(200);
    let after = admin.get(&board_of(&board.group)).await;
    assert_eq!(after.body["columns"].as_array().unwrap().len(), 4);

    stranger
        .get(&board_of(&board.group))
        .await
        .assert_status(404);
}
