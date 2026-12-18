SELECT coalesce(max(position), 0) + 1 AS "position!" FROM docs.doc_pages
WHERE doc_id = $1 AND parent_page_id IS NOT DISTINCT FROM $2
