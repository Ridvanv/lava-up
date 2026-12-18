SELECT EXISTS (SELECT 1 FROM docs.doc_pages page
WHERE page.id = $1 AND docs.doc_is_visible(page.doc_id, $2, $3)) AS "found!"
