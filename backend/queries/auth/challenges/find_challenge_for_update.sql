SELECT challenge.id, challenge.user_id, challenge.client AS "client: ClientKind",
       challenge.attempts,
       (challenge.used_at IS NULL
        AND challenge.expires_at > now()
        AND account.status = 'active'
        AND (account.locked_until IS NULL OR account.locked_until <= now())) AS "usable!"
FROM auth.login_challenges challenge
JOIN auth.users account ON account.id = challenge.user_id
WHERE challenge.token_hash = $1
FOR UPDATE OF challenge
