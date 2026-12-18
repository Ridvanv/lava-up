SELECT count(*) AS "count!" FROM workspaces.todo_lists WHERE workspace_id=$1 AND archived_at IS NULL
