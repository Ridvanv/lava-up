UPDATE tasks.tasks SET parent_task_id = $2, position = $3 WHERE id = $1
