SELECT id, task_id, name, position, created_at, updated_at
FROM tasks.task_checklists WHERE task_id = $1 ORDER BY position, id
