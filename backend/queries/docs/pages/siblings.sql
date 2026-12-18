SELECT id, position FROM docs.doc_pages
WHERE doc_id = $1 AND parent_page_id IS NOT DISTINCT FROM $2
ORDER BY position, id
