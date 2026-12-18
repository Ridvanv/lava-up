//! The workbook rows must carry exactly the values the overview holds.

use uuid::Uuid;

use super::*;
use crate::{
    progress::{CategoryCounts, Progress},
    reporting::model::{
        DropdownOptionCount, FieldSummaries, NumberFieldSummary, TimeSummary, UserTime,
    },
};

#[test]
fn workbook_rows_carry_the_same_values_as_the_overview() {
    let overview = Overview {
        progress: Progress {
            tasks: CategoryCounts {
                not_started: 1,
                active: 1,
                completed: 3,
                cancelled: 0,
            },
            points: CategoryCounts {
                not_started: 8,
                active: 3,
                completed: 7,
                cancelled: 0,
            },
        },
        total_tasks: 5,
        unassigned_tasks: 2,
        time: TimeSummary {
            estimate_minutes: 90,
            spent_seconds: 600,
            by_user: vec![UserTime {
                user_id: Uuid::now_v7(),
                user_name: "Ana".into(),
                seconds: 600,
            }],
        },
        fields: FieldSummaries {
            numbers: vec![NumberFieldSummary {
                field_id: Uuid::now_v7(),
                name: "Effort".into(),
                value_count: 1,
                sum: 20.5,
                average: 20.5,
            }],
            dropdowns: vec![DropdownOptionCount {
                field_id: Uuid::now_v7(),
                field_name: "Area".into(),
                option_id: Uuid::now_v7(),
                option_name: "Backend".into(),
                count: 1,
            }],
        },
        sprint_history: Vec::new(),
    };

    let data = rows(&overview);
    assert_eq!(data.len(), 19);
    assert_eq!(data[5][2], Cell::Integer(60));
    assert_eq!(data[11][2], Cell::Integer(5));
    assert_eq!(data[12][2], Cell::Integer(2));
    assert_eq!(data[14][2], Cell::Integer(600));
    assert_eq!(data[16][2], Cell::Decimal(20.5));
    assert_eq!(data[18][2], Cell::Integer(1));
    assert_eq!(&workbook(&overview).unwrap()[..4], b"PK\x03\x04");
}

#[test]
fn pdf_contains_overview_text() {
    let overview = Overview {
        progress: Progress {
            tasks: CategoryCounts {
                not_started: 1,
                active: 1,
                completed: 3,
                cancelled: 0,
            },
            points: CategoryCounts::default(),
        },
        total_tasks: 10,
        unassigned_tasks: 2,
        time: TimeSummary {
            estimate_minutes: 90,
            spent_seconds: 600,
            by_user: vec![UserTime {
                user_id: Uuid::now_v7(),
                user_name: "Ana".into(),
                seconds: 600,
            }],
        },
        fields: FieldSummaries::default(),
        sprint_history: Vec::new(),
    };
    let bytes = pdf::document(&overview).expect("pdf");
    assert_eq!(&bytes[..4], b"%PDF");
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("Lava Up Overview Report"));
    assert!(text.contains("Total tasks: 10"));
}
