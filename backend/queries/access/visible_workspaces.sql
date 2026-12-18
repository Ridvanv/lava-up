SELECT workspace.id, workspace.name,
       COALESCE(member.workspace_role, 'manage') AS "workspace_role!: WorkspaceRole"
FROM workspaces.workspaces workspace
LEFT JOIN workspaces.workspace_members member
  ON member.workspace_id = workspace.id AND member.user_id = $1
WHERE $2::boolean OR (member.user_id IS NOT NULL AND workspace.archived_at IS NULL)
ORDER BY lower(workspace.name)
