INSERT INTO tasks.time_entries (task_id, group_id, user_id, started_at, note)
VALUES ($1, $2, $3, clock_timestamp(), $4) RETURNING id
