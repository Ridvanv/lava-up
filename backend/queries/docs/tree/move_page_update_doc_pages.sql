UPDATE docs.doc_pages SET parent_page_id = $2, depth = $3, updated_at = clock_timestamp()
WHERE id = $1
