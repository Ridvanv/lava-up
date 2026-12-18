SELECT EXISTS(SELECT 1 FROM workspaces.groups WHERE folder_id = $1 AND archived_at IS NULL) AS "exists!"
