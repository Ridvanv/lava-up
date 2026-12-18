WITH scoped AS (
    SELECT task_id FROM tasks.scope_tasks($1::text, $2, $3, $4, $5, $6, $7)
),
open_tasks AS (
    SELECT task.id, coalesce(task.story_points, 0) AS points
    FROM scoped
    JOIN tasks.tasks task ON task.id = scoped.task_id
    JOIN workspaces.statuses status ON status.id = task.status_id
    WHERE status.category::text IN ('not_started', 'active')
),
assigned AS (
    SELECT assignee.user_id, account.display_name,
           count(*)::bigint AS "open_tasks!",
           coalesce(sum(open_tasks.points), 0)::bigint AS "open_points!"
    FROM open_tasks
    JOIN tasks.task_assignees assignee ON assignee.task_id = open_tasks.id
    JOIN auth.users account ON account.id = assignee.user_id
    GROUP BY assignee.user_id, account.display_name
),
unassigned AS (
    SELECT NULL::uuid AS user_id, 'Unassigned'::text AS display_name,
           count(*)::bigint AS "open_tasks!",
           coalesce(sum(open_tasks.points), 0)::bigint AS "open_points!"
    FROM open_tasks
    WHERE NOT EXISTS (
        SELECT 1 FROM tasks.task_assignees assignee
        WHERE assignee.task_id = open_tasks.id)
),
combined AS (SELECT * FROM assigned UNION ALL SELECT * FROM unassigned)
SELECT user_id, display_name AS "display_name!", "open_tasks!", "open_points!"
FROM combined
WHERE "open_tasks!" > 0
ORDER BY lower(display_name), user_id
