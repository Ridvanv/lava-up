SELECT token_ciphertext, token_hint, webhook_secret_ciphertext, webhook_secret_hint,
       default_owner, default_repo, updated_at
FROM integrations.github_settings
WHERE singleton
