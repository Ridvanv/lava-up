INSERT INTO docs.doc_page_snapshots (page_id, workspace_id, up_to_sequence, state)
VALUES ($1, $2, $3, $4)
ON CONFLICT (page_id, up_to_sequence) DO NOTHING
