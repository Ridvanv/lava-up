SELECT EXISTS (SELECT 1 FROM workspaces.workspace_members member WHERE member.user_id = $1 AND member.workspace_id = $2)
