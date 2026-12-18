//! Due-date board response: one column per generated bucket.

use serde::Serialize;
use time::Date;
use utoipa::ToSchema;

use crate::{
    pagination::{Paginated, SortedPageRequest},
    reporting::model::DateBoard,
    tasks::{
        dto::TaskResponse,
        order::{TaskOrder, TaskSort},
    },
    validation::day_text,
};

#[derive(Serialize, ToSchema)]
pub struct DateBoardResponse {
    pub time_zone: String,
    pub buckets: Vec<DateBucketResponse>,
}

#[derive(Serialize, ToSchema)]
pub struct DateBucketResponse {
    #[serde(with = "day_text")]
    #[schema(value_type = String, example = "2026-11-19")]
    pub start: Date,
    pub task_count: i64,
    pub points: i64,
    pub items: Vec<TaskResponse>,
    /// More cards: `GET /groups/{id}/date-board` with the same filters,
    /// `bucket`, `from`, `to` and this cursor.
    pub next_cursor: Option<String>,
}

impl DateBoardResponse {
    pub fn new(board: DateBoard, page: SortedPageRequest) -> Self {
        let order = TaskOrder::by(TaskSort::Position);
        Self {
            time_zone: board.time_zone,
            buckets: board
                .buckets
                .into_iter()
                .map(|bucket| {
                    let cards: Paginated<TaskResponse> =
                        Paginated::from_sorted_rows(bucket.tasks, page, |task| {
                            order.cursor_of(task)
                        });
                    DateBucketResponse {
                        start: bucket.start,
                        task_count: bucket.task_count,
                        points: bucket.points,
                        items: cards.items,
                        next_cursor: cards.next_cursor,
                    }
                })
                .collect(),
        }
    }
}
