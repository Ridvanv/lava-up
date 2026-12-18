SELECT GREATEST(
    COALESCE((SELECT MAX(sequence) FROM docs.doc_page_updates WHERE page_id = $1), 0),
    COALESCE((SELECT MAX(up_to_sequence) FROM docs.doc_page_snapshots WHERE page_id = $1), 0)
) + 1
