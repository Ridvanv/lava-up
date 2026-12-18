UPDATE tasks.recurrence_series
SET stopped_at = coalesce(stopped_at, clock_timestamp()), updated_at = clock_timestamp()
WHERE id = $1
