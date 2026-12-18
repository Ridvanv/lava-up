SELECT page.doc_id, page.workspace_id,
       (page.archived_at IS NOT NULL OR doc.archived_at IS NOT NULL) AS "archived!"
FROM docs.doc_pages page JOIN docs.docs doc ON doc.id = page.doc_id
WHERE page.id = $1
