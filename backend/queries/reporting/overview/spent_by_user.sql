WITH scoped AS (
    SELECT task_id FROM tasks.scope_tasks($1::text, $2, $3, $4, $5, $6, $7)
)
SELECT entry.user_id,
       account.display_name AS "user_name!",
       coalesce(sum(floor(EXTRACT(EPOCH FROM
                  (entry.ended_at - entry.started_at)))), 0)::bigint AS "seconds!"
FROM tasks.time_entries entry
JOIN scoped ON scoped.task_id = entry.task_id
JOIN auth.users account ON account.id = entry.user_id
WHERE entry.ended_at IS NOT NULL
GROUP BY entry.user_id, account.display_name
ORDER BY lower(account.display_name), entry.user_id
