SELECT id AS "id!" FROM (
    SELECT created_by AS id FROM tasks.tasks WHERE id = $1 AND created_by IS NOT NULL
    UNION SELECT user_id FROM tasks.task_assignees WHERE task_id = $1
    UNION SELECT user_id FROM tasks.task_watchers WHERE task_id = $1
) AS recipients ORDER BY id
