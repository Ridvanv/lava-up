SELECT session.id AS session_id, session.family_id, session.user_id,
       session.client AS "client: ClientKind",
       session.csrf_token_hash, session.family_expires_at,
       (session.replaced_by IS NOT NULL) AS "replaced!",
       (session.replaced_by IS NOT NULL
        AND session.revoked_at > now() - make_interval(secs => $2)) AS "replaced_recently!",
       (session.revoked_at IS NULL
        AND session.refresh_expires_at > now()
        AND session.family_expires_at > now()
        AND account.status = 'active') AS "usable!"
FROM auth.sessions session
JOIN auth.users account ON account.id = session.user_id
WHERE session.refresh_token_hash = $1
FOR UPDATE OF session
