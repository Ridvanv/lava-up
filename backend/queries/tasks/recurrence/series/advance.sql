UPDATE tasks.recurrence_series
SET latest_task_id = $2, occurrences = $3, updated_at = clock_timestamp()
WHERE id = $1
