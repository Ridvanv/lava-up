SELECT page.id, page.doc_id, page.parent_page_id, page.depth, page.position, page.title,
       page.version,
       (SELECT count(*) FROM docs.doc_pages child
        WHERE child.parent_page_id = page.id AND child.archived_at IS NULL) AS "child_count!",
       page.updated_at, page.archived_at
FROM docs.doc_pages page
WHERE page.doc_id = $1
  AND page.parent_page_id IS NOT DISTINCT FROM $2
  AND (page.archived_at IS NOT NULL) = $3
  AND ($4::bigint IS NULL OR (page.position::bigint, page.id) > ($4::bigint, $5::uuid))
ORDER BY page.position, page.id
LIMIT $6
