INSERT INTO tasks.task_assignees (task_id, group_id, user_id, assigned_by)
VALUES ($1, $2, $3, $4)
ON CONFLICT (task_id, user_id) DO NOTHING
