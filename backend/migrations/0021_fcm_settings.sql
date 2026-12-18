-- Firebase Cloud Messaging for the whole workspace, saved from the settings page like GitHub
-- and OneDrive. The service account JSON is an AES-256-GCM ciphertext (never returned by the
-- API); `client_email` identifies which account is stored. Unset values fall back to env.
CREATE TABLE integrations.fcm_settings (
    singleton                  boolean PRIMARY KEY DEFAULT true CHECK (singleton),
    enabled                    boolean,
    project_id                 text CHECK (project_id IS NULL OR char_length(project_id) BETWEEN 1 AND 100),
    service_account_ciphertext bytea,
    client_email               text CHECK (client_email IS NULL OR char_length(client_email) BETWEEN 1 AND 320),
    updated_at                 timestamptz NOT NULL DEFAULT now(),
    updated_by                 uuid REFERENCES auth.users (id) ON DELETE SET NULL,
    CONSTRAINT fcm_settings_account_pair
        CHECK ((service_account_ciphertext IS NULL) = (client_email IS NULL))
);
