//! Builds the `.xlsx` workbook. The same domain value that feeds the
//! JSON response feeds these rows, so an export cannot drift from the API.

pub mod pdf;

use rust_xlsxwriter::{Format, Workbook, Worksheet, XlsxError};

use crate::reporting::model::Overview;

/// One workbook cell, typed so Excel keeps numbers as numbers.
#[derive(Debug, Clone, PartialEq)]
pub enum Cell {
    Text(String),
    Integer(i64),
    Decimal(f64),
}

impl Cell {
    fn text(value: impl Into<String>) -> Self {
        Self::Text(value.into())
    }
}

/// Every row of the single "Overview" sheet: section, name, value, detail.
pub fn rows(overview: &Overview) -> Vec<Vec<Cell>> {
    let tasks = &overview.progress.tasks;
    let points = &overview.progress.points;
    let mut rows = vec![vec![
        Cell::text("Section"),
        Cell::text("Name"),
        Cell::text("Value"),
        Cell::text("Detail"),
    ]];
    rows.extend([
        row("progress", "completed_tasks", tasks.completed, "tasks"),
        row("progress", "active_tasks", tasks.active, "tasks"),
        row("progress", "not_started_tasks", tasks.not_started, "tasks"),
        row("progress", "cancelled_tasks", tasks.cancelled, "tasks"),
        optional_row("progress", "tasks_percent", tasks.percent(), "tasks"),
        row("progress", "completed_points", points.completed, "points"),
        row("progress", "active_points", points.active, "points"),
        row(
            "progress",
            "not_started_points",
            points.not_started,
            "points",
        ),
        row("progress", "cancelled_points", points.cancelled, "points"),
        optional_row("progress", "points_percent", points.percent(), "points"),
        row(
            "tasks",
            "total_tasks",
            overview.total_tasks,
            "subtasks included",
        ),
        row(
            "tasks",
            "unassigned_tasks",
            overview.unassigned_tasks,
            "subtasks included",
        ),
        row(
            "time",
            "estimate_minutes",
            overview.time.estimate_minutes,
            "own estimates",
        ),
        row(
            "time",
            "spent_seconds",
            overview.time.spent_seconds,
            "stopped entries",
        ),
    ]);
    for user in &overview.time.by_user {
        rows.push(vec![
            Cell::text("time by user"),
            Cell::text(user.user_name.clone()),
            Cell::Integer(user.seconds),
            Cell::text(user.user_id.to_string()),
        ]);
    }
    for field in &overview.fields.numbers {
        rows.extend([
            vec![
                Cell::text("number field"),
                Cell::text(format!("{} sum", field.name)),
                Cell::Decimal(field.sum),
                Cell::text(field.field_id.to_string()),
            ],
            vec![
                Cell::text("number field"),
                Cell::text(format!("{} average", field.name)),
                Cell::Decimal(field.average),
                Cell::text(format!("value_count={}", field.value_count)),
            ],
        ]);
    }
    for option in &overview.fields.dropdowns {
        rows.push(vec![
            Cell::text("dropdown option"),
            Cell::text(option.option_name.clone()),
            Cell::Integer(option.count),
            Cell::text(format!("{} / {}", option.field_name, option.option_id)),
        ]);
    }
    for sprint in &overview.sprint_history {
        rows.push(vec![
            Cell::text("sprint history"),
            Cell::text(sprint.name.clone()),
            Cell::Integer(sprint.completion.completed_tasks),
            Cell::text(sprint.end_date.to_string()),
        ]);
    }
    rows
}

fn row(section: &str, name: &str, value: i64, detail: &str) -> Vec<Cell> {
    vec![
        Cell::text(section),
        Cell::text(name),
        Cell::Integer(value),
        Cell::text(detail),
    ]
}

fn optional_row(section: &str, name: &str, value: Option<i64>, detail: &str) -> Vec<Cell> {
    vec![
        Cell::text(section),
        Cell::text(name),
        value.map_or_else(|| Cell::text(String::new()), Cell::Integer),
        Cell::text(detail),
    ]
}

fn write_rows(sheet: &mut Worksheet, data: Vec<Vec<Cell>>) -> Result<(), XlsxError> {
    let header = Format::new().set_bold();
    for (row_index, row) in data.into_iter().enumerate() {
        let Ok(excel_row) = u32::try_from(row_index) else {
            continue;
        };
        for (column_index, cell) in row.into_iter().enumerate() {
            let Ok(excel_column) = u16::try_from(column_index) else {
                continue;
            };
            match cell {
                Cell::Text(value) => {
                    if excel_row == 0 {
                        sheet.write_with_format(excel_row, excel_column, value, &header)?;
                    } else {
                        sheet.write(excel_row, excel_column, value)?;
                    }
                }
                Cell::Integer(value) => {
                    sheet.write(excel_row, excel_column, value)?;
                }
                Cell::Decimal(value) => {
                    sheet.write(excel_row, excel_column, value)?;
                }
            }
        }
    }
    Ok(())
}

/// Serializes an overview to an in-memory `.xlsx` workbook.
pub fn workbook(overview: &Overview) -> Result<Vec<u8>, XlsxError> {
    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet();
    sheet.set_name("Overview")?;
    sheet.set_column_width(0, 18)?;
    sheet.set_column_width(1, 28)?;
    sheet.set_column_width(2, 18)?;
    sheet.set_column_width(3, 48)?;
    write_rows(sheet, rows(overview))?;
    workbook.save_to_buffer()
}

#[cfg(test)]
mod tests;
