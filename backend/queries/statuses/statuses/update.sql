UPDATE workspaces.statuses
SET name = COALESCE($2, name),
    color = COALESCE($3, color),
    category = COALESCE($4, category),
    requires_note = COALESCE($5, requires_note)
WHERE id = $1
