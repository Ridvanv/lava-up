INSERT INTO tasks.task_counters (group_id, last_number) VALUES ($1, 1)
ON CONFLICT (group_id) DO UPDATE SET last_number = task_counters.last_number + 1
RETURNING last_number
