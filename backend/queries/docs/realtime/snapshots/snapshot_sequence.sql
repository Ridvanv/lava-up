SELECT COALESCE(MAX(up_to_sequence), 0) FROM docs.doc_page_snapshots WHERE page_id = $1
