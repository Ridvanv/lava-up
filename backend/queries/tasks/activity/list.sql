SELECT entry.id, entry.kind AS "kind: ActivityKind", entry.actor_id,
       actor.display_name AS "actor_name?", entry.occurred_at, entry.details
FROM tasks.task_activity entry
LEFT JOIN auth.users actor ON actor.id = entry.actor_id
WHERE entry.task_id = $1 AND ($2::uuid IS NULL OR entry.id > $2)
ORDER BY entry.id
LIMIT $3
