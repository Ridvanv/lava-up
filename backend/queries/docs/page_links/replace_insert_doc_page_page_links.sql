INSERT INTO docs.doc_page_page_links (page_id, workspace_id, target_page_id)
SELECT $1, $2, target_page_id FROM unnest($3::uuid[]) AS target_page_id
