SELECT entry.id, entry.task_id,
       work_group.key || '-' || task.number AS "task_key!", task.title AS task_title,
       entry.user_id, account.display_name AS user_name,
       entry.started_at, entry.ended_at, entry.note
FROM tasks.time_entries entry
JOIN tasks.tasks task ON task.id = entry.task_id
JOIN workspaces.groups work_group ON work_group.id = task.group_id
JOIN workspaces.workspaces workspace ON workspace.id = work_group.workspace_id
JOIN auth.users account ON account.id = entry.user_id
WHERE ($1::uuid IS NULL OR entry.id = $1)
  AND ($2::uuid IS NULL OR entry.task_id = $2)
  AND ($3::uuid IS NULL OR entry.user_id = $3)
  AND ($4::date IS NULL OR (entry.started_at AT TIME ZONE workspace.time_zone)::date >= $4)
  AND ($5::date IS NULL OR (entry.started_at AT TIME ZONE workspace.time_zone)::date <= $5)
  AND (NOT $6::bool OR $7::bool
       OR (workspace.archived_at IS NULL AND work_group.archived_at IS NULL
           AND EXISTS (SELECT 1 FROM workspaces.group_members member
                       WHERE member.group_id = work_group.id AND member.user_id = $8)))
  AND ($9::uuid IS NULL OR entry.id > $9)
ORDER BY entry.id
LIMIT $10
