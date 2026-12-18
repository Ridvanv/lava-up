SELECT task_id, group_id FROM tasks.task_group_links WHERE group_id = ANY($1)
