SELECT coalesce(max(depth), 0) - (SELECT depth FROM docs.doc_pages WHERE id = $1) AS "height!"
FROM docs.page_subtree($1)
