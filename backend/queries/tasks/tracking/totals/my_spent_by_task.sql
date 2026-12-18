SELECT task.id AS task_id, work_group.key || '-' || task.number AS "task_key!",
       task.title AS task_title,
       coalesce(sum(floor(EXTRACT(EPOCH FROM (entry.ended_at - entry.started_at)))), 0)::bigint AS "seconds!"
FROM tasks.time_entries entry
JOIN tasks.tasks task ON task.id = entry.task_id
JOIN workspaces.groups work_group ON work_group.id = task.group_id
JOIN workspaces.workspaces workspace ON workspace.id = work_group.workspace_id
WHERE entry.user_id = $1 AND entry.ended_at IS NOT NULL
  AND (entry.started_at AT TIME ZONE workspace.time_zone)::date BETWEEN $2 AND $3
  AND ($4::bool OR (workspace.archived_at IS NULL AND work_group.archived_at IS NULL
       AND EXISTS (SELECT 1 FROM workspaces.group_members member
                   WHERE member.group_id = work_group.id AND member.user_id = $1)))
GROUP BY task.id, work_group.key, task.number, task.title
ORDER BY task.id
