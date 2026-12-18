INSERT INTO integrations.fcm_settings (
    singleton, enabled, project_id, service_account_ciphertext, client_email, updated_by
)
VALUES (true, $1, $2, $3, $4, $5)
ON CONFLICT (singleton) DO UPDATE
SET enabled = EXCLUDED.enabled,
    project_id = EXCLUDED.project_id,
    service_account_ciphertext = EXCLUDED.service_account_ciphertext,
    client_email = EXCLUDED.client_email,
    updated_by = EXCLUDED.updated_by,
    updated_at = now()
