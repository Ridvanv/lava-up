SELECT EXISTS (SELECT 1 FROM workspaces.group_members member WHERE member.group_id = $1 AND member.user_id = $2)
