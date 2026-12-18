//! A cursor continues every bucket, and invalid board queries are refused.

use crate::common::{
    TestApp, reporting,
    tasks::{self, Board},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn date_board_pages_each_column_and_validates_queries(db: PgPool) {
    let app = TestApp::new(db);
    let (developer_id, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;

    let task_with =
        |title: &str, due: &str| json!({ "title": title, "due_date": due, "story_points": 3 });
    let first = tasks::id(
        &tasks::create_with(&admin, &board.group, task_with("First", "2026-11-16")).await,
    );
    let second = tasks::id(
        &tasks::create_with(&admin, &board.group, task_with("Second", "2026-11-16")).await,
    );
    tasks::create_with(&admin, &board.group, task_with("Third", "2026-11-18")).await;

    let day = "from=2026-11-16&to=2026-11-18&bucket=day";
    // Keyset paging returns the next cards of every column, keeping its totals.
    let page_one = admin
        .get(&format!(
            "{}?{day}&limit=1",
            reporting::date_board(&board.group)
        ))
        .await;
    page_one.assert_status(200);
    assert_eq!(page_one.body["buckets"][0]["items"][0]["id"], first);
    let cursor = page_one.body["buckets"][0]["next_cursor"]
        .as_str()
        .unwrap()
        .to_owned();
    let page_two = admin
        .get(&format!(
            "{}?{day}&limit=1&cursor={cursor}",
            reporting::date_board(&board.group)
        ))
        .await;
    page_two.assert_status(200);
    let columns = reporting::buckets(&page_two.body);
    assert_eq!(columns[0], ("2026-11-16".into(), 2, 6, vec![second]));
    assert!(page_two.body["buckets"][0]["next_cursor"].is_null());

    for invalid in [
        "from=2026-11-18&to=2026-11-16&bucket=day",
        "from=2026-11-16&to=2026-11-18&bucket=day&cursor=not-a-cursor",
        "from=2025-01-01&to=2026-12-31&bucket=day",
    ] {
        let refused = admin
            .get(&format!(
                "{}?{invalid}",
                reporting::date_board(&board.group)
            ))
            .await;
        refused.assert_status(422);
        assert!(
            !refused.body["error"]["fields"]
                .as_object()
                .unwrap()
                .is_empty()
        );
    }
    // Missing required bounds are a malformed query, not a field error.
    admin
        .get(&format!(
            "{}?bucket=day",
            reporting::date_board(&board.group)
        ))
        .await
        .assert_status(400);
    let unknown = admin
        .get(&format!(
            "{}?from=2026-11-16&to=2026-11-18&bucket=year",
            reporting::date_board(&board.group)
        ))
        .await;
    unknown.assert_status(400);
}
