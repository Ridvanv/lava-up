SELECT u.id
FROM auth.users u
WHERE u.id = ANY($1::uuid[])
  AND (EXISTS (SELECT 1 FROM workspaces.workspace_members wm WHERE wm.workspace_id = $2 AND wm.user_id = u.id)
       OR EXISTS (SELECT 1 FROM workspaces.group_members gm JOIN workspaces.groups g ON g.id = gm.group_id WHERE g.workspace_id = $2 AND gm.user_id = u.id))
