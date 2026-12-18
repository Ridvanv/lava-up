SELECT id FROM tasks.attachments WHERE page_id = $1 AND id = ANY($2)
