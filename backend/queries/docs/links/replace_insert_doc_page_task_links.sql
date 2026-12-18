INSERT INTO docs.doc_page_task_links (page_id, workspace_id, task_id)
SELECT $1, $2, task_id FROM unnest($3::uuid[]) AS task_id
