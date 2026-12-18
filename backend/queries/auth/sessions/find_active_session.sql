SELECT session.id AS session_id, session.family_id, session.user_id,
       session.client AS "client: ClientKind",
       session.csrf_token_hash, session.expires_at, account.email, account.display_name,
       account.role AS "role: Role"
FROM auth.sessions session
JOIN auth.users account ON account.id = session.user_id
WHERE session.token_hash = $1
  AND session.revoked_at IS NULL
  AND session.expires_at > now()
  AND account.status = 'active'
