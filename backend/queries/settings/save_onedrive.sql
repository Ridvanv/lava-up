INSERT INTO integrations.onedrive_settings (
    singleton, access_token_ciphertext, access_token_hint, encryption_key_ciphertext, folder,
    interval_hours, updated_by
)
VALUES (true, $1, $2, $3, $4, $5, $6)
ON CONFLICT (singleton) DO UPDATE
SET access_token_ciphertext = EXCLUDED.access_token_ciphertext,
    access_token_hint = EXCLUDED.access_token_hint,
    encryption_key_ciphertext = EXCLUDED.encryption_key_ciphertext,
    folder = EXCLUDED.folder,
    interval_hours = EXCLUDED.interval_hours,
    updated_by = EXCLUDED.updated_by,
    updated_at = now()
