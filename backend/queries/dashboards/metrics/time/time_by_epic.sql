WITH scoped AS (
    SELECT task_id FROM tasks.scope_tasks($1::text, $2, $3, $4, $5, $6, $7)
)
SELECT epic.id AS epic_id, coalesce(epic.name, 'No epic') AS "name!",
       coalesce(sum(floor(EXTRACT(EPOCH FROM
           (entry.ended_at - entry.started_at)))), 0)::bigint AS "seconds!"
FROM scoped
JOIN tasks.tasks task ON task.id = scoped.task_id
JOIN tasks.time_entries entry ON entry.task_id = scoped.task_id AND entry.ended_at IS NOT NULL
LEFT JOIN tasks.epics epic ON epic.id = task.epic_id
GROUP BY epic.id, epic.name
ORDER BY lower(coalesce(epic.name, 'No epic')), epic.id
