INSERT INTO tasks.time_entries (task_id, group_id, user_id, started_at, ended_at, note)
VALUES ($1, $2, $3, $4, $5, $6) RETURNING id
