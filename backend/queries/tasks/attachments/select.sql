SELECT file.id, file.workspace_id, file.task_id, file.page_id, file.comment_id,
       file.filename, file.content_type, file.size_bytes, file.checksum_sha256,
       file.object_key, file.uploaded_by, uploader.display_name AS "uploader_name?",
       file.created_at
FROM tasks.attachments file
LEFT JOIN auth.users uploader ON uploader.id = file.uploaded_by
WHERE ($1::uuid IS NULL OR file.id = $1)
  AND ($2::uuid IS NULL OR file.task_id = $2)
  AND ($3::uuid IS NULL OR file.page_id = $3)
ORDER BY file.id
