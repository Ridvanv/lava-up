WITH RECURSIVE tree AS (
    SELECT id, 0 AS level FROM tasks.tasks WHERE id = $1
    UNION ALL
    SELECT child.id, tree.level + 1 FROM tasks.tasks child JOIN tree ON child.parent_task_id = tree.id
    WHERE $2 AND child.archived_at IS NULL)
SELECT task.id AS "id!", tree.level AS "level!" FROM tasks.tasks task JOIN tree ON tree.id = task.id
ORDER BY tree.level, task.position, task.id
