DELETE FROM docs.doc_page_subscriptions
WHERE page_id = $1 AND user_id = $2 AND connection_id = $3
