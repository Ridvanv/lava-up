INSERT INTO tasks.task_watchers (task_id, group_id, user_id) VALUES ($1, $2, $3)
ON CONFLICT (task_id, user_id) DO NOTHING
