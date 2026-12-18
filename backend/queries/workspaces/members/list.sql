SELECT account.id AS user_id, account.email, account.display_name,
       account.role AS "role: Role",
       member.workspace_role AS "workspace_role: crate::access::model::WorkspaceRole",
       account.status AS "status: UserStatus",
       member.added_at
FROM workspaces.workspace_members member
JOIN auth.users account ON account.id = member.user_id
WHERE member.workspace_id = $1
  AND ($2::uuid IS NULL OR member.user_id > $2)
ORDER BY member.user_id
LIMIT $3
