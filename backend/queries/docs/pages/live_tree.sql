-- Every live page of a doc whose ancestors are live too (an archived page hides its subtree),
-- parents before children, siblings in order. Capped for shared views.
WITH RECURSIVE tree AS (
    SELECT page.id, ARRAY[page.position] AS path
    FROM docs.doc_pages page
    WHERE page.doc_id = $1 AND page.parent_page_id IS NULL AND page.archived_at IS NULL
    UNION ALL
    SELECT child.id, tree.path || child.position
    FROM docs.doc_pages child
    JOIN tree ON child.parent_page_id = tree.id
    WHERE child.archived_at IS NULL
)
SELECT page.id, page.doc_id, page.workspace_id, page.parent_page_id, page.depth, page.position,
       page.title, page.body, page.plain_text, page.version, page.created_by, page.updated_by,
       page.created_at, page.updated_at, page.archived_at
FROM tree
JOIN docs.doc_pages page ON page.id = tree.id
ORDER BY tree.path
LIMIT $2
