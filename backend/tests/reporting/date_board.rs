//! Due-date columns: every bucket exists, including the empty ones.

use crate::common::{
    TestApp, reporting, sprints,
    tasks::{self, Board},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn date_board_generates_empty_buckets_and_respects_filters(db: PgPool) {
    let app = TestApp::new(db);
    let (developer_id, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;

    let task_with = |title: &str, due: Option<&str>, points: i64, parent: Option<&str>| {
        json!({ "title": title, "due_date": due, "story_points": points,
                "parent_task_id": parent })
    };
    let first = tasks::id(
        &tasks::create_with(
            &admin,
            &board.group,
            task_with("First", Some("2026-11-16"), 3, None),
        )
        .await,
    );
    let second = tasks::id(
        &tasks::create_with(
            &admin,
            &board.group,
            task_with("Second", Some("2026-11-16"), 5, None),
        )
        .await,
    );
    let third = tasks::id(
        &tasks::create_with(
            &admin,
            &board.group,
            task_with("Third", Some("2026-11-18"), 2, None),
        )
        .await,
    );
    let child = tasks::id(
        &tasks::create_with(
            &admin,
            &board.group,
            task_with("Hidden child", Some("2026-11-17"), 1, Some(&first)),
        )
        .await,
    );
    tasks::create_with(
        &admin,
        &board.group,
        task_with("December", Some("2026-12-01"), 8, None),
    )
    .await;
    tasks::create_with(&admin, &board.group, task_with("Undated", None, 1, None)).await;

    let day = "from=2026-11-16&to=2026-11-18&bucket=day";
    let response = admin
        .get(&format!("{}?{day}", reporting::date_board(&board.group)))
        .await;
    response.assert_status(200);
    assert_eq!(response.body["time_zone"], "UTC");
    let columns = reporting::buckets(&response.body);
    assert_eq!(
        columns,
        vec![
            (
                "2026-11-16".into(),
                2,
                8,
                vec![first.clone(), second.clone()]
            ),
            ("2026-11-17".into(), 0, 0, vec![]),
            ("2026-11-18".into(), 1, 2, vec![third.clone()]),
        ]
    );

    let with_children = admin
        .get(&format!(
            "{}?{day}&include_subtasks=true",
            reporting::date_board(&board.group)
        ))
        .await;
    with_children.assert_status(200);
    assert_eq!(
        reporting::buckets(&with_children.body)[1],
        ("2026-11-17".into(), 1, 1, vec![child])
    );

    let weeks = admin
        .get(&format!(
            "{}?from=2026-11-16&to=2026-12-01&bucket=week",
            reporting::date_board(&board.group)
        ))
        .await;
    weeks.assert_status(200);
    let columns = reporting::buckets(&weeks.body);
    assert_eq!(columns.len(), 3);
    assert_eq!(
        (columns[0].0.as_str(), columns[0].1, columns[0].2),
        ("2026-11-16", 3, 10)
    );
    assert_eq!(columns[1], ("2026-11-23".into(), 0, 0, vec![]));
    assert_eq!(columns[2].0, "2026-11-30");

    let months = admin
        .get(&format!(
            "{}?from=2026-11-16&to=2026-12-31&bucket=month",
            reporting::date_board(&board.group)
        ))
        .await;
    months.assert_status(200);
    let columns = reporting::buckets(&months.body);
    assert_eq!(
        (columns[0].0.as_str(), columns[0].1, columns[0].2),
        ("2026-11-01", 3, 10)
    );
    assert_eq!(
        (columns[1].0.as_str(), columns[1].1, columns[1].2),
        ("2026-12-01", 1, 8)
    );

    // A sprint filter narrows cards; counts still come from that same set.
    let sprint_id = sprints::create(&admin, &board.group, "Sprint", developer_id).await;
    admin
        .post(
            &sprints::sprint_tasks(&sprint_id),
            json!({ "task_ids": [first] }),
        )
        .await
        .assert_status(204);
    let filtered = admin
        .get(&format!(
            "{}?{day}&sprint_id={sprint_id}",
            reporting::date_board(&board.group)
        ))
        .await;
    filtered.assert_status(200);
    assert_eq!(
        reporting::buckets(&filtered.body)[0],
        ("2026-11-16".into(), 1, 3, vec![first])
    );
}
