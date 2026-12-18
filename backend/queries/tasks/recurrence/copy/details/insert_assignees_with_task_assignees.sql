WITH map AS (SELECT * FROM unnest($1::uuid[], $2::uuid[]) AS m(old_id, new_id))
INSERT INTO tasks.task_assignees (task_id, group_id, user_id, assigned_by, assigned_at)
SELECT map.new_id, $3, assignee.user_id, assignee.assigned_by, clock_timestamp()
FROM tasks.task_assignees assignee JOIN map ON map.old_id = assignee.task_id
WHERE EXISTS (SELECT 1 FROM workspaces.group_members member
              WHERE member.group_id = $3 AND member.user_id = assignee.user_id)
