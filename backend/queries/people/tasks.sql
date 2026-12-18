-- Open tasks assigned to a person that the viewer can see, the soonest due first.
SELECT task.id, work_group.key || '-' || task.number AS "key!", task.title,
       task.workspace_id, space.name AS space_name, work_group.name AS list_name,
       status.name AS status_name, status.color AS status_color,
       status.category::text AS "status_category!", task.due_date
FROM tasks.task_assignees assignee
JOIN tasks.tasks task ON task.id = assignee.task_id AND task.archived_at IS NULL
JOIN workspaces.statuses status ON status.id = task.status_id
JOIN workspaces.groups work_group ON work_group.id = task.group_id AND work_group.archived_at IS NULL
JOIN workspaces.workspaces space ON space.id = task.workspace_id AND space.archived_at IS NULL
WHERE assignee.user_id = $1
  AND status.category IN ('not_started', 'active')
  AND ($2 OR EXISTS (SELECT 1 FROM workspaces.group_members member
                     WHERE member.group_id = task.group_id AND member.user_id = $3))
ORDER BY task.due_date NULLS LAST, task.id DESC
LIMIT 100
