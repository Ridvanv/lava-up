WITH RECURSIVE subtree AS (
    SELECT id FROM tasks.tasks WHERE id = $1
    UNION ALL
    SELECT child.id FROM tasks.tasks child JOIN subtree ON child.parent_task_id = subtree.id)
SELECT entry.user_id, account.display_name AS user_name,
       coalesce(sum(floor(EXTRACT(EPOCH FROM (entry.ended_at - entry.started_at)))), 0)::bigint AS "seconds!"
FROM tasks.time_entries entry
JOIN auth.users account ON account.id = entry.user_id
WHERE entry.task_id IN (SELECT id FROM subtree) AND entry.ended_at IS NOT NULL
GROUP BY entry.user_id, account.display_name
ORDER BY lower(account.display_name), entry.user_id
