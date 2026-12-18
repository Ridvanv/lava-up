INSERT INTO integrations.github_settings (
    singleton, token_ciphertext, token_hint, webhook_secret_ciphertext, webhook_secret_hint,
    default_owner, default_repo, updated_by
)
VALUES (true, $1, $2, $3, $4, $5, $6, $7)
ON CONFLICT (singleton) DO UPDATE
SET token_ciphertext = EXCLUDED.token_ciphertext,
    token_hint = EXCLUDED.token_hint,
    webhook_secret_ciphertext = EXCLUDED.webhook_secret_ciphertext,
    webhook_secret_hint = EXCLUDED.webhook_secret_hint,
    default_owner = EXCLUDED.default_owner,
    default_repo = EXCLUDED.default_repo,
    updated_by = EXCLUDED.updated_by,
    updated_at = now()
