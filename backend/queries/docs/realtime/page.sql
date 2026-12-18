SELECT page.doc_id, page.workspace_id,
       (page.archived_at IS NOT NULL OR doc.archived_at IS NOT NULL) AS "archived!"
FROM docs.doc_pages page
JOIN docs.docs doc ON doc.id = page.doc_id
WHERE page.id = $1
  AND docs.doc_is_visible(page.doc_id, $2,
        EXISTS (SELECT 1 FROM auth.users actor
                WHERE actor.id = $2 AND actor.role = 'admin'))
