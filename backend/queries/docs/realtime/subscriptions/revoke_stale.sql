DELETE FROM docs.doc_page_subscriptions sub
USING docs.doc_pages page JOIN docs.docs doc ON doc.id = page.doc_id
WHERE sub.page_id = $1
  AND (page.archived_at IS NOT NULL OR doc.archived_at IS NOT NULL
       OR NOT docs.doc_is_visible(doc.id, sub.user_id,
             EXISTS (SELECT 1 FROM auth.users actor
                     WHERE actor.id = sub.user_id AND actor.role = 'admin')))
RETURNING sub.user_id,
          CASE WHEN page.archived_at IS NOT NULL OR doc.archived_at IS NOT NULL
               THEN 'page_archived' ELSE 'access_revoked' END AS "reason!"
