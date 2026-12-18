SELECT id,todo_list_id,workspace_id,text,done,position,created_by,created_at,updated_at FROM workspaces.todo_items WHERE id=$1
