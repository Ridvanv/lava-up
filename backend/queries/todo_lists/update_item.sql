UPDATE workspaces.todo_items SET text=$2, done=$3, position=$4, updated_at=now() WHERE id=$1 RETURNING id,todo_list_id,workspace_id,text,done,position,created_by,created_at,updated_at
