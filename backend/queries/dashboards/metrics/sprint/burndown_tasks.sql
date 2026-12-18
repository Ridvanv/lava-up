WITH scoped AS (
    SELECT task_id FROM tasks.scope_tasks('sprint', $1, NULL, NULL, NULL, NULL, NULL)
)
SELECT task.id AS task_id, coalesce(task.story_points, 0) AS "points!",
       task.status_id AS current_status,
       change.occurred_at AS "occurred_at?",
       change.details->>'from' AS "from_status?",
        change.details->>'to' AS "to_status?"
FROM scoped
JOIN tasks.tasks task ON task.id = scoped.task_id
LEFT JOIN tasks.task_activity change ON change.task_id = task.id
    AND change.kind = 'status_changed'
ORDER BY task.id, change.occurred_at, change.id
