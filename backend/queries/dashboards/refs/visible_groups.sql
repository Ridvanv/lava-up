SELECT work_group.id
FROM workspaces.groups work_group
JOIN workspaces.workspaces workspace ON workspace.id = work_group.workspace_id
WHERE work_group.workspace_id = $1
  AND ($3 OR (workspace.archived_at IS NULL AND work_group.archived_at IS NULL
       AND EXISTS (
           SELECT 1 FROM workspaces.group_members member
           WHERE member.group_id = work_group.id AND member.user_id = $2)))
ORDER BY work_group.id
