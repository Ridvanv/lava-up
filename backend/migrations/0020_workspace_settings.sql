-- Workspace settings (the instance, "Lava Up Workspace" in the app): its profile and the
-- integrations an admin connects from the settings page instead of environment variables.
-- Environment variables keep working: a value stored here wins, an unset one falls back to env.

-- The workspace profile: one row, created on first save.
CREATE TABLE ops.instance_profile (
    singleton  boolean PRIMARY KEY DEFAULT true CHECK (singleton),
    name       text NOT NULL CHECK (char_length(btrim(name)) BETWEEN 1 AND 80),
    color      text NOT NULL CHECK (color ~ '^#[0-9a-f]{6}$'),
    updated_at timestamptz NOT NULL DEFAULT now(),
    updated_by uuid REFERENCES auth.users (id) ON DELETE SET NULL
);

-- GitHub for the whole workspace. Secrets are AES-256-GCM ciphertexts (never returned by the
-- API); `*_hint` keeps the last four characters so admins can tell which value is stored.
CREATE TABLE integrations.github_settings (
    singleton               boolean PRIMARY KEY DEFAULT true CHECK (singleton),
    token_ciphertext        bytea,
    token_hint              text CHECK (token_hint IS NULL OR char_length(token_hint) <= 8),
    webhook_secret_ciphertext bytea,
    webhook_secret_hint     text CHECK (webhook_secret_hint IS NULL OR char_length(webhook_secret_hint) <= 8),
    default_owner           text CHECK (default_owner IS NULL OR char_length(default_owner) BETWEEN 1 AND 100),
    default_repo            text CHECK (default_repo IS NULL OR char_length(default_repo) BETWEEN 1 AND 100),
    updated_at              timestamptz NOT NULL DEFAULT now(),
    updated_by              uuid REFERENCES auth.users (id) ON DELETE SET NULL,
    CONSTRAINT github_settings_token_pair CHECK ((token_ciphertext IS NULL) = (token_hint IS NULL)),
    CONSTRAINT github_settings_secret_pair
        CHECK ((webhook_secret_ciphertext IS NULL) = (webhook_secret_hint IS NULL)),
    CONSTRAINT github_settings_repo_needs_owner CHECK (default_repo IS NULL OR default_owner IS NOT NULL)
);

-- The repository a space creates branches in, overriding the workspace default.
CREATE TABLE integrations.github_space_repos (
    workspace_id uuid PRIMARY KEY REFERENCES workspaces.workspaces (id) ON DELETE CASCADE,
    repo_owner   text NOT NULL CHECK (char_length(repo_owner) BETWEEN 1 AND 100),
    repo_name    text NOT NULL CHECK (char_length(repo_name) BETWEEN 1 AND 100),
    updated_at   timestamptz NOT NULL DEFAULT now(),
    updated_by   uuid REFERENCES auth.users (id) ON DELETE SET NULL
);

-- OneDrive backup for the whole workspace (backups always cover all data).
CREATE TABLE integrations.onedrive_settings (
    singleton                 boolean PRIMARY KEY DEFAULT true CHECK (singleton),
    access_token_ciphertext   bytea,
    access_token_hint         text CHECK (access_token_hint IS NULL OR char_length(access_token_hint) <= 8),
    encryption_key_ciphertext bytea,
    folder                    text CHECK (folder IS NULL OR char_length(folder) BETWEEN 1 AND 400),
    interval_hours            integer CHECK (interval_hours IS NULL OR interval_hours BETWEEN 0 AND 720),
    updated_at                timestamptz NOT NULL DEFAULT now(),
    updated_by                uuid REFERENCES auth.users (id) ON DELETE SET NULL,
    CONSTRAINT onedrive_settings_token_pair
        CHECK ((access_token_ciphertext IS NULL) = (access_token_hint IS NULL))
);

ALTER TYPE ops.audit_action ADD VALUE IF NOT EXISTS 'workspace_profile_updated';
ALTER TYPE ops.audit_action ADD VALUE IF NOT EXISTS 'integration_settings_updated';
