UPDATE tasks.time_entries SET ended_at = clock_timestamp(), updated_at = clock_timestamp()
WHERE user_id = $1 AND ended_at IS NULL
