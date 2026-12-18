UPDATE tasks.time_entries SET started_at = $2, ended_at = $3, note = $4,
                        updated_at = clock_timestamp()
WHERE id = $1
