SELECT p.id
FROM docs.doc_pages p
WHERE p.workspace_id = $1
  AND p.id = ANY($2::uuid[])
  AND docs.doc_is_visible(p.doc_id, $3, $4)
