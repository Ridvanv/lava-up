INSERT INTO docs.doc_page_subscriptions
    (page_id, workspace_id, user_id, connection_id)
SELECT page.id, $2, $3, $4
FROM docs.doc_pages page JOIN docs.docs doc ON doc.id = page.doc_id
WHERE page.id = $1 AND page.archived_at IS NULL AND doc.archived_at IS NULL
  AND docs.doc_is_visible(page.doc_id, $3,
        EXISTS (SELECT 1 FROM auth.users actor
                WHERE actor.id = $3 AND actor.role = 'admin'))
ON CONFLICT (page_id, connection_id)
DO UPDATE SET last_seen_at = clock_timestamp()
