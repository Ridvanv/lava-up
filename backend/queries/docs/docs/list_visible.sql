SELECT id, workspace_id, group_id, sprint_id, folder_id, name, created_by, created_at, updated_at, archived_at
FROM docs.docs
WHERE workspace_id = $1
  AND ($2::uuid IS NULL OR group_id = $2)
  AND ($3::uuid IS NULL OR sprint_id = $3)
  AND ($4::uuid IS NULL OR folder_id = $4)
  AND docs.doc_is_visible(id, $5, $6)
  AND ($7::uuid IS NULL OR id > $7)
ORDER BY id
LIMIT $8
