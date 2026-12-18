INSERT INTO workspaces.workspace_members (workspace_id, user_id, added_by)
SELECT $1, account.id, $2 FROM auth.users account WHERE account.status <> 'deactivated'
ON CONFLICT (workspace_id, user_id) DO NOTHING
