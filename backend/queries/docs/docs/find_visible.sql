SELECT id, workspace_id, group_id, sprint_id, folder_id, name, created_by, created_at, updated_at, archived_at
FROM docs.docs
WHERE id = $1 AND docs.doc_is_visible(id, $2, $3)
