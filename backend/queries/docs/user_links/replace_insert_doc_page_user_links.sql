INSERT INTO docs.doc_page_user_links (page_id, workspace_id, user_id)
SELECT $1, $2, user_id FROM unnest($3::uuid[]) AS user_id
