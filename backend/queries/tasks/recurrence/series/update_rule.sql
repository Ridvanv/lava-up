UPDATE tasks.recurrence_series
SET mode = $2, unit = $3, every = $4, weekdays = $5, month_day = $6, ends_on = $7,
    max_occurrences = $8, copy_subtasks = $9, stopped_at = NULL,
    schedule_version = schedule_version + 1, updated_at = clock_timestamp()
WHERE id = $1
