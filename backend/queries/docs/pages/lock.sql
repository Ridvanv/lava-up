SELECT id, doc_id, workspace_id, parent_page_id, depth, position, title, body, plain_text,
       version, created_by, updated_by, created_at, updated_at, archived_at
FROM docs.doc_pages WHERE id = $1 FOR UPDATE
