SELECT enabled, project_id, service_account_ciphertext, client_email, updated_at
FROM integrations.fcm_settings
WHERE singleton
