UPDATE workspaces.group_members SET direct = false
WHERE group_id = $1 AND user_id = $2 AND direct
