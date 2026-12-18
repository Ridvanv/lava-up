INSERT INTO workspaces.statuses (group_id, name, color, category, position, created_by, requires_note)
VALUES ($1, $2, $3, $4,
        (SELECT coalesce(max(position), 0) + 1 FROM workspaces.statuses WHERE group_id = $1), $5, $6)
RETURNING id, group_id, name, color, category AS "category: StatusCategory", position,
          is_default, requires_note, created_at, updated_at, archived_at
