INSERT INTO chat.channel_members (channel_id, user_id)
SELECT $1, account.id FROM auth.users account WHERE account.id = $2 AND account.status = 'active'
ON CONFLICT (channel_id, user_id) DO NOTHING
