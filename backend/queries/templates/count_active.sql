SELECT count(*) AS "count!" FROM workspaces.templates WHERE workspace_id=$1 AND archived_at IS NULL
