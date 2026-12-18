SELECT comment.id, comment.task_id, comment.author_id,
       author.display_name AS "author_name?", comment.body,
       (SELECT coalesce(jsonb_agg(jsonb_build_object('user_id', account.id,
                                                     'display_name', account.display_name)
                                  ORDER BY lower(account.display_name), account.id),
                        '[]'::jsonb)
        FROM tasks.comment_mentions mention JOIN auth.users account ON account.id = mention.user_id
        WHERE mention.comment_id = comment.id) AS "mentions!: Json<Vec<MentionLabel>>",
       (SELECT coalesce(jsonb_agg(jsonb_build_object('id', file.id, 'filename', file.filename,
                                                     'content_type', file.content_type,
                                                     'size_bytes', file.size_bytes)
                                  ORDER BY file.id), '[]'::jsonb)
        FROM tasks.attachments file
        WHERE file.comment_id = comment.id) AS "attachments!: Json<Vec<FileLabel>>",
       comment.created_at, comment.edited_at
FROM tasks.task_comments comment
LEFT JOIN auth.users author ON author.id = comment.author_id
WHERE ($1::uuid IS NULL OR comment.id = $1)
  AND ($2::uuid IS NULL OR comment.task_id = $2)
  AND ($3::uuid IS NULL OR comment.id > $3)
ORDER BY comment.id
LIMIT $4
