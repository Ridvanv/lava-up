SELECT message.id, message.channel_id, message.author_id, author.display_name AS "author_name?",
       message.parent_id,
       CASE WHEN message.deleted_at IS NULL THEN message.body ELSE '' END AS "body!",
       CASE WHEN message.deleted_at IS NULL THEN message.mentions ELSE '[]'::jsonb END AS "mentions!",
       message.created_at, message.edited_at, message.deleted_at, message.is_system,
       (SELECT count(*) FROM chat.messages reply
        WHERE reply.parent_id = message.id AND reply.deleted_at IS NULL) AS "reply_count!",
       (SELECT max(reply.created_at) FROM chat.messages reply
        WHERE reply.parent_id = message.id AND reply.deleted_at IS NULL) AS "last_reply_at?"
FROM chat.messages message
LEFT JOIN auth.users author ON author.id = message.author_id
WHERE message.id = $1
