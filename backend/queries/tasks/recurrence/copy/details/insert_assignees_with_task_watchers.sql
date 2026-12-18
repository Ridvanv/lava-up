WITH map AS (SELECT * FROM unnest($1::uuid[], $2::uuid[]) AS m(old_id, new_id))
INSERT INTO tasks.task_watchers (task_id, group_id, user_id)
SELECT map.new_id, $3, assignee.user_id
FROM tasks.task_assignees assignee JOIN map ON map.old_id = assignee.task_id
WHERE EXISTS (SELECT 1 FROM workspaces.group_members member
              WHERE member.group_id = $3 AND member.user_id = assignee.user_id)
ON CONFLICT DO NOTHING
