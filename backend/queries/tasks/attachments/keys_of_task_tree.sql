WITH RECURSIVE subtree AS (
    SELECT id FROM tasks.tasks WHERE id = $1
    UNION ALL
    SELECT child.id FROM tasks.tasks child JOIN subtree ON child.parent_task_id = subtree.id
)
SELECT object_key FROM tasks.attachments WHERE task_id IN (SELECT id FROM subtree)
