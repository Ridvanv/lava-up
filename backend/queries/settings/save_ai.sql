INSERT INTO integrations.ai_settings (singleton, provider, model, api_key_ciphertext, api_key_hint, updated_by)
VALUES (true, $1, $2, $3, $4, $5)
ON CONFLICT (singleton) DO UPDATE
SET provider = EXCLUDED.provider,
    model = EXCLUDED.model,
    api_key_ciphertext = EXCLUDED.api_key_ciphertext,
    api_key_hint = EXCLUDED.api_key_hint,
    updated_by = EXCLUDED.updated_by,
    updated_at = now()
