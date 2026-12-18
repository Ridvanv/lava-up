INSERT INTO tasks.task_tags (task_id, workspace_id, tag_id, added_by) VALUES ($1, $2, $3, $4)
ON CONFLICT (task_id, tag_id) DO NOTHING
