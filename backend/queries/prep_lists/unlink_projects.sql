-- Drops the list as default of every project not in `$2`.
DELETE FROM workspaces.prep_list_projects
WHERE prep_list_id = $1 AND NOT (group_id = ANY($2))
