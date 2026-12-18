SELECT id, group_id, name, color, category AS "category: StatusCategory", position,
       is_default, requires_note, created_at, updated_at, archived_at
FROM workspaces.statuses WHERE id = $1
