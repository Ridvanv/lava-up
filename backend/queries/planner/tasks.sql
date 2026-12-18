SELECT task.id, work_group.key || '-' || task.number AS "key!", task.title,
       task.workspace_id, space.name AS space_name, task.group_id, work_group.name AS list_name,
       status.name AS status_name, status.color AS status_color,
       status.category::text AS "status_category!", task.priority::text AS priority,
       task.start_date, task.due_date, task.time_estimate_minutes, task.story_points,
       ARRAY(SELECT assignee.user_id FROM tasks.task_assignees assignee
             WHERE assignee.task_id = task.id ORDER BY assignee.user_id) AS "assignee_ids!"
FROM tasks.tasks task
JOIN workspaces.groups work_group ON work_group.id = task.group_id AND work_group.archived_at IS NULL
JOIN workspaces.workspaces space ON space.id = task.workspace_id AND space.archived_at IS NULL
JOIN workspaces.statuses status ON status.id = task.status_id
WHERE task.archived_at IS NULL
  AND EXISTS (SELECT 1 FROM tasks.task_assignees assignee WHERE assignee.task_id = task.id)
  AND (($3 AND task.start_date IS NULL AND task.due_date IS NULL
        AND status.category IN ('not_started', 'active'))
       OR COALESCE(task.start_date, task.due_date) <= $2 AND COALESCE(task.due_date, task.start_date) >= $1)
  AND ($4 OR EXISTS (SELECT 1 FROM workspaces.group_members member
                     WHERE member.group_id = task.group_id AND member.user_id = $5))
ORDER BY COALESCE(task.due_date, task.start_date) NULLS LAST, task.id
LIMIT 2000
