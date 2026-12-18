-- A person's latest task comments that the viewer can see.
SELECT comment.id, comment.body, comment.created_at,
       task.id AS task_id, work_group.key || '-' || task.number AS "task_key!", task.title AS task_title,
       work_group.name AS list_name, space.name AS space_name
FROM tasks.task_comments comment
JOIN tasks.tasks task ON task.id = comment.task_id AND task.archived_at IS NULL
JOIN workspaces.groups work_group ON work_group.id = task.group_id AND work_group.archived_at IS NULL
JOIN workspaces.workspaces space ON space.id = task.workspace_id AND space.archived_at IS NULL
WHERE comment.author_id = $1
  AND ($2 OR EXISTS (SELECT 1 FROM workspaces.group_members member
                     WHERE member.group_id = task.group_id AND member.user_id = $3))
ORDER BY comment.id DESC
LIMIT 50
