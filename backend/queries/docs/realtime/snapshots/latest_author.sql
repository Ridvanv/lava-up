SELECT author_id FROM docs.doc_page_updates WHERE page_id = $1 ORDER BY sequence DESC LIMIT 1
