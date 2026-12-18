INSERT INTO docs.doc_page_updates
    (page_id, workspace_id, sequence, update, author_id, connection_id)
SELECT $1, $2, 1, $3, NULL, $4
WHERE NOT EXISTS (SELECT 1 FROM docs.doc_page_updates WHERE page_id = $1)
