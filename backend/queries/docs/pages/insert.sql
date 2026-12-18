INSERT INTO docs.doc_pages (id, doc_id, workspace_id, parent_page_id, depth, position, title,
                       body, plain_text, created_by, updated_by)
VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $10)
