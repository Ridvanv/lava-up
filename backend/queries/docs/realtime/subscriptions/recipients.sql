SELECT DISTINCT sub.user_id
FROM docs.doc_page_subscriptions sub
JOIN docs.doc_pages page ON page.id = sub.page_id
JOIN docs.docs doc ON doc.id = page.doc_id
WHERE sub.page_id = $1 AND page.archived_at IS NULL AND doc.archived_at IS NULL
  AND docs.doc_is_visible(doc.id, sub.user_id,
        EXISTS (SELECT 1 FROM auth.users actor
                WHERE actor.id = sub.user_id AND actor.role = 'admin'))
