WITH RECURSIVE subtree AS (
    SELECT id FROM tasks.tasks WHERE id = $1
    UNION ALL
    SELECT child.id FROM tasks.tasks child JOIN subtree ON child.parent_task_id = subtree.id
)
UPDATE tasks.tasks SET archived_at = now()
WHERE id IN (SELECT id FROM subtree) AND archived_at IS NULL
RETURNING id AS "id!"
