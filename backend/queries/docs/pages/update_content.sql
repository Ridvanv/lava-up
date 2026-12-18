UPDATE docs.doc_pages
SET title = $2, body = $3, plain_text = $4, version = version + 1, updated_by = $5,
    updated_at = clock_timestamp()
WHERE id = $1
RETURNING version
