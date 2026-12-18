SELECT COALESCE(MAX(position),0)+1 AS "pos!" FROM workspaces.todo_items WHERE todo_list_id=$1
