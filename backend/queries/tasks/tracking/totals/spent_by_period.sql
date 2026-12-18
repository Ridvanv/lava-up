WITH RECURSIVE subtree AS (
    SELECT id FROM tasks.tasks WHERE id = $1
    UNION ALL
    SELECT child.id FROM tasks.tasks child JOIN subtree ON child.parent_task_id = subtree.id)
SELECT date_trunc($2::text, entry.started_at AT TIME ZONE $3::text)::date AS "start!",
       coalesce(sum(floor(EXTRACT(EPOCH FROM (entry.ended_at - entry.started_at)))), 0)::bigint AS "seconds!"
FROM tasks.time_entries entry
WHERE entry.task_id IN (SELECT id FROM subtree) AND entry.ended_at IS NOT NULL
GROUP BY 1
ORDER BY 1
