WITH RECURSIVE ancestors AS (
    SELECT parent.id, parent.parent_task_id, parent.archived_at
    FROM tasks.tasks child JOIN tasks.tasks parent ON parent.id = child.parent_task_id
    WHERE child.id = $1
    UNION ALL
    SELECT task.id, task.parent_task_id, task.archived_at
    FROM tasks.tasks task JOIN ancestors ON task.id = ancestors.parent_task_id
)
SELECT EXISTS (SELECT 1 FROM ancestors WHERE archived_at IS NOT NULL) AS "found!"
