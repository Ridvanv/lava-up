SELECT id, category AS "category: StatusCategory"
FROM workspaces.statuses WHERE group_id = $1
