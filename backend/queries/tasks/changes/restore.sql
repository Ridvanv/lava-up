WITH RECURSIVE restored AS (
    SELECT id FROM tasks.tasks WHERE id = $1
    UNION ALL
    SELECT child.id FROM tasks.tasks child JOIN restored ON child.parent_task_id = restored.id
    WHERE child.archived_at = $2
)
UPDATE tasks.tasks SET archived_at = NULL
WHERE id IN (SELECT id FROM restored)
RETURNING id AS "id!"
