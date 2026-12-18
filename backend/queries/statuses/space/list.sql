-- Every active status of every active list in a space the viewer can see, with the list it is in.
-- $1 space, $2 viewer, $3 sees_all.
SELECT status.id, status.group_id, status.name, status.color,
       status.category AS "category: StatusCategory", status.position,
       status.is_default, status.requires_note, status.created_at, status.updated_at,
       status.archived_at
FROM workspaces.statuses status
JOIN workspaces.groups work_group ON work_group.id = status.group_id
WHERE work_group.workspace_id = $1
  AND work_group.archived_at IS NULL
  AND status.archived_at IS NULL
  AND ($3 OR EXISTS (
       SELECT 1 FROM workspaces.group_members member
       WHERE member.group_id = work_group.id AND member.user_id = $2))
ORDER BY status.group_id, status.position
