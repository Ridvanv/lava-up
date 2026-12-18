INSERT INTO tasks.task_counters (group_id, last_number) VALUES ($1, $2)
ON CONFLICT (group_id) DO UPDATE SET last_number = task_counters.last_number + $2
RETURNING last_number
