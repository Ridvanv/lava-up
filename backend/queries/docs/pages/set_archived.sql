UPDATE docs.doc_pages
SET archived_at = CASE WHEN $2 THEN coalesce(archived_at, clock_timestamp()) END,
    updated_at = clock_timestamp()
WHERE id = $1
