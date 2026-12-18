//! The caller's own time across every workspace they can see.

use axum::{Json, extract::State};

use super::Reader;
use crate::{
    error::AppResult,
    http::{extract::ApiQuery, paths},
    pagination::{self, Paginated},
    tasks::tracking::{
        dto::{DateRangeQuery, MyEntriesQuery, MyTotalsResponse, TimeEntryResponse, day_range},
        service::TimeService,
    },
    workspaces::model::Viewer,
};

/// The caller's own entries that started in the date range, oldest first,
/// cursor-paginated. Only tasks the caller can see.
#[utoipa::path(
    get, path = paths::tracking::MY_ENTRIES, tag = "time",
    params(MyEntriesQuery),
    responses(
        (status = 200, body = Paginated<TimeEntryResponse>), (status = 401),
        (status = 422, description = "Invalid date range, limit or cursor"),
    )
)]
pub async fn entries(
    State(time): State<TimeService>,
    caller: Reader,
    ApiQuery(query): ApiQuery<MyEntriesQuery>,
) -> AppResult<Json<Paginated<TimeEntryResponse>>> {
    let range = day_range(&query.from, &query.to)?;
    let page = pagination::page(query.limit, query.cursor.as_deref())?;
    let rows = time
        .my_entries(Viewer::of(&caller.session), range, page)
        .await?;
    Ok(Json(Paginated::from_rows(rows, page, |entry| entry.id)))
}

/// The caller's stopped time over the date range: per day, per week and per
/// task. Running timers are not counted until they stop.
#[utoipa::path(
    get, path = paths::tracking::MY_TOTALS, tag = "time",
    params(DateRangeQuery),
    responses(
        (status = 200, body = MyTotalsResponse), (status = 401),
        (status = 422, description = "Invalid date range"),
    )
)]
pub async fn totals(
    State(time): State<TimeService>,
    caller: Reader,
    ApiQuery(query): ApiQuery<DateRangeQuery>,
) -> AppResult<Json<MyTotalsResponse>> {
    let range = day_range(&query.from, &query.to)?;
    let totals = time.my_totals(Viewer::of(&caller.session), range).await?;
    Ok(Json(totals.into()))
}
