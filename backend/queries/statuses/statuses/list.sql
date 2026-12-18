SELECT id, group_id, name, color, category AS "category: StatusCategory", position,
       is_default, requires_note, created_at, updated_at, archived_at
FROM workspaces.statuses
WHERE group_id = $1 AND (archived_at IS NOT NULL) = $2
ORDER BY position, id
