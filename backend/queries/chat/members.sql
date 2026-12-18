SELECT account.id AS user_id, account.display_name, member.joined_at
FROM chat.channel_members member
JOIN auth.users account ON account.id = member.user_id
WHERE member.channel_id = $1
ORDER BY lower(account.display_name), account.id
