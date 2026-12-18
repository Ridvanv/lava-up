SELECT access_token_ciphertext, access_token_hint, encryption_key_ciphertext, folder,
       interval_hours, updated_at
FROM integrations.onedrive_settings
WHERE singleton
