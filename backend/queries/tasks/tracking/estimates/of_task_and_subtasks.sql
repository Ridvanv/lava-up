WITH RECURSIVE subtree AS (
    SELECT id FROM tasks.tasks WHERE id = $1
    UNION ALL
    SELECT child.id FROM tasks.tasks child JOIN subtree ON child.parent_task_id = subtree.id)
SELECT (SELECT time_estimate_minutes FROM tasks.tasks WHERE id = $1) AS own,
       coalesce(sum(task.time_estimate_minutes), 0)::bigint AS "total!"
FROM tasks.tasks task
WHERE task.id IN (SELECT id FROM subtree)
