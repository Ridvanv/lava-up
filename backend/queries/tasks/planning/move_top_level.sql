UPDATE tasks.tasks SET sprint_id = $2 WHERE id = ANY($1) AND parent_task_id IS NULL
