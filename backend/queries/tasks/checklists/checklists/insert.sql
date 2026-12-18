INSERT INTO tasks.task_checklists (task_id, name, position, created_by)
VALUES ($1, $2,
        (SELECT coalesce(max(position), 0) + 1 FROM tasks.task_checklists WHERE task_id = $1),
        $3)
RETURNING id
