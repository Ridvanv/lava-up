SELECT state FROM docs.doc_page_snapshots WHERE page_id = $1 ORDER BY up_to_sequence DESC LIMIT 1
