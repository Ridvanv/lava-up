UPDATE tasks.time_entries SET ended_at = clock_timestamp(), updated_at = clock_timestamp()
WHERE id = $1
