WITH scoped AS (
    SELECT task_id, estimate_minutes FROM tasks.scope_tasks(
        $1::text, $2, $3, $4, $5, $6, $7)
),
totals AS (
    SELECT count(*)::bigint AS "total_tasks!",
           count(*) FILTER (WHERE NOT EXISTS (
               SELECT 1 FROM tasks.task_assignees assignee
               WHERE assignee.task_id = scoped.task_id))::bigint AS "unassigned_tasks!",
           coalesce(sum(scoped.estimate_minutes), 0)::bigint AS "estimate_minutes!"
    FROM scoped
),
spent AS (
    SELECT coalesce(sum(floor(EXTRACT(EPOCH FROM
               (entry.ended_at - entry.started_at)))), 0)::bigint AS "spent_seconds!"
    FROM tasks.time_entries entry JOIN scoped ON scoped.task_id = entry.task_id
    WHERE entry.ended_at IS NOT NULL
)
SELECT totals."total_tasks!", totals."unassigned_tasks!",
       totals."estimate_minutes!", spent."spent_seconds!"
FROM totals CROSS JOIN spent
