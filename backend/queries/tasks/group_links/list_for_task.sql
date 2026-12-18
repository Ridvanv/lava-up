SELECT task_id, group_id, created_by, created_at FROM tasks.task_group_links WHERE task_id = $1 ORDER BY group_id
