-- Active lists of a space the viewer can see. $1 space, $2 viewer, $3 sees_all.
SELECT id
FROM workspaces.groups work_group
WHERE workspace_id = $1
  AND archived_at IS NULL
  AND ($3 OR EXISTS (
       SELECT 1 FROM workspaces.group_members member
       WHERE member.group_id = work_group.id AND member.user_id = $2))
ORDER BY id
