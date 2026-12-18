//! The workbook carries exactly the totals the JSON overview returns.

use std::io::{Cursor, Read};

use crate::common::{
    TestApp, fields, reporting, statuses,
    tasks::{self, Board},
    tracking,
};
use axum::http::header;
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;
use zip::ZipArchive;

#[sqlx::test]
async fn exports_have_the_same_totals_as_the_api(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let workflow = statuses::list(&admin, &board.group).await;
    let done = statuses::id_of(&workflow, "Done").to_owned();
    let first = tasks::id(
        &tasks::create_with(
            &admin,
            &board.group,
            json!({ "title": "First", "status_id": done, "story_points": 5 }),
        )
        .await,
    );
    tasks::create_with(
        &admin,
        &board.group,
        json!({ "title": "Second", "story_points": 3 }),
    )
    .await;
    admin
        .put(&tracking::estimate(&first), json!({ "minutes": 60 }))
        .await
        .assert_status(200);
    tracking::log(&admin, &first, "2026-11-04T09:00:00Z", 600).await;
    let points = fields::create(&admin, &board.group, "Points", "number", &[]).await;
    admin
        .put(
            &fields::value_of(&first, &fields::id(&points)),
            json!({ "value": 7.5 }),
        )
        .await
        .assert_status(200);

    let overview = admin.get(&reporting::group_overview(&board.group)).await;
    overview.assert_status(200);
    assert_eq!(overview.body["total_tasks"], 2);
    assert_eq!(overview.body["time"]["spent_seconds"], 600);

    let export = admin.get(&reporting::group_xlsx(&board.group)).await;
    export.assert_status(200);
    assert!(
        export.headers[header::CONTENT_TYPE]
            .to_str()
            .unwrap()
            .starts_with("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet")
    );
    assert!(
        export.headers[header::CONTENT_DISPOSITION]
            .to_str()
            .unwrap()
            .contains(&format!("group-{}-overview.xlsx", board.group))
    );
    assert_eq!(&export.raw[..4], b"PK\x03\x04");

    // Opening the workbook back up proves it carries the API's totals.
    let mut archive = ZipArchive::new(Cursor::new(&export.raw)).unwrap();
    let mut sheet = String::new();
    archive
        .by_name("xl/worksheets/sheet1.xml")
        .unwrap()
        .read_to_string(&mut sheet)
        .unwrap();
    let mut labels = String::new();
    archive
        .by_name("xl/sharedStrings.xml")
        .unwrap()
        .read_to_string(&mut labels)
        .unwrap();
    assert!(labels.contains("total_tasks"));
    assert!(labels.contains("spent_seconds"));
    for value in ["<v>2</v>", "<v>600</v>", "<v>60</v>", "<v>7.5</v>"] {
        assert!(sheet.contains(value), "missing {value} in {sheet}");
    }

    let workspace = admin
        .get(&reporting::workspace_xlsx(&board.workspace))
        .await;
    workspace.assert_status(200);
    assert_eq!(&workspace.raw[..4], b"PK\x03\x04");

    let pdf = admin.get(&reporting::group_pdf(&board.group)).await;
    pdf.assert_status(200);
    assert!(
        pdf.headers[header::CONTENT_TYPE]
            .to_str()
            .unwrap()
            .starts_with("application/pdf")
    );
    assert!(
        pdf.headers[header::CONTENT_DISPOSITION]
            .to_str()
            .unwrap()
            .contains(&format!("group-{}-overview.pdf", board.group))
    );
    assert_eq!(&pdf.raw[..4], b"%PDF");
    let pdf_text = String::from_utf8_lossy(&pdf.raw);
    assert!(pdf_text.contains("Lava Up Overview Report"));
    assert!(pdf_text.contains("Total tasks: 2"));

    let ws_pdf = admin.get(&reporting::workspace_pdf(&board.workspace)).await;
    ws_pdf.assert_status(200);
    assert_eq!(&ws_pdf.raw[..4], b"%PDF");
}
