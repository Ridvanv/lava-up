WITH RECURSIVE ancestors AS (
    SELECT id, parent_task_id FROM tasks.tasks WHERE id = $2
    UNION ALL
    SELECT task.id, task.parent_task_id
    FROM tasks.tasks task JOIN ancestors ON task.id = ancestors.parent_task_id
)
SELECT EXISTS (SELECT 1 FROM ancestors WHERE id = $1) AS "found!"
