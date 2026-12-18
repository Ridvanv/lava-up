SELECT page.id AS page_id, page.doc_id, page.title, page.updated_at
FROM docs.doc_page_task_links link
JOIN docs.doc_pages page ON page.id = link.page_id
WHERE link.task_id = $1
  AND page.archived_at IS NULL
  AND docs.doc_is_visible(page.doc_id, $2, $3)
  AND ($4::uuid IS NULL OR page.id > $4)
ORDER BY page.id
LIMIT $5
