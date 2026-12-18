UPDATE workspaces.todo_lists SET name=$2, description=$3, updated_at=now() WHERE id=$1 RETURNING id,workspace_id,name,description,created_by,created_at,updated_at,archived_at
