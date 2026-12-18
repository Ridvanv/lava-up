INSERT INTO tasks.attachments (id, workspace_id, task_id, page_id, comment_id, filename,
                         content_type, size_bytes, checksum_sha256, object_key, uploaded_by)
VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
