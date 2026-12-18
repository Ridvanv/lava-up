-- Accounts, sessions, one-time tokens and two-factor authentication.

-- Global application roles. Permissions per role are defined in code.
CREATE TYPE auth.user_role AS ENUM ('admin', 'project_manager', 'product_owner', 'developer');

-- invited: created by an admin, has not set a password yet.
-- active: can log in.
-- deactivated: cannot log in; all sessions revoked.
CREATE TYPE auth.user_status AS ENUM ('invited', 'active', 'deactivated');

-- Which transport a session belongs to. Web sessions use cookies + CSRF;
-- native sessions use `Authorization: Bearer`. A token only works on its own transport.
CREATE TYPE auth.session_client AS ENUM ('web', 'native');

-- ---------------------------------------------------------------------------
-- Users and authentication
-- ---------------------------------------------------------------------------

CREATE TABLE auth.users (
    id                    uuid PRIMARY KEY DEFAULT uuidv7(),
    email                 text NOT NULL,
    display_name          text NOT NULL,
    password_hash         text,
    role                  auth.user_role NOT NULL,
    status                auth.user_status NOT NULL DEFAULT 'invited',
    failed_login_attempts integer NOT NULL DEFAULT 0,
    locked_until          timestamptz,
    password_changed_at   timestamptz,
    created_at            timestamptz NOT NULL DEFAULT now(),
    updated_at            timestamptz NOT NULL DEFAULT now(),

    -- Emails are stored normalized (trimmed, lowercase) by the application.
    CONSTRAINT users_email_normalized CHECK (email = lower(btrim(email))),
    CONSTRAINT users_email_length CHECK (char_length(email) BETWEEN 3 AND 254),
    CONSTRAINT users_display_name_length CHECK (char_length(btrim(display_name)) BETWEEN 1 AND 100),
    CONSTRAINT users_failed_attempts_non_negative CHECK (failed_login_attempts >= 0),
    -- Active users must have a password (invited ones never set one; deactivated may lack one if never activated).
    CONSTRAINT users_password_required CHECK (status <> 'active' OR password_hash IS NOT NULL)
);

CREATE UNIQUE INDEX users_email_key ON auth.users (email);
-- The last-admin rule locks every active admin; keep that lookup cheap.
CREATE INDEX users_active_admins_idx ON auth.users (id) WHERE role = 'admin' AND status = 'active';

CREATE TRIGGER users_set_updated_at
    BEFORE UPDATE ON auth.users
    FOR EACH ROW EXECUTE FUNCTION util.set_updated_at();

-- Server-side sessions with rotating refresh tokens.
--
-- One row is one short-lived access session. Refreshing replaces the row with a new
-- one in the same family (one family per login) and links the old row to it via
-- `replaced_by`. Presenting an already-replaced refresh token means it was copied,
-- so the whole family is revoked. Clients hold random tokens; only SHA-256 hashes
-- are stored.
CREATE TABLE auth.sessions (
    id                 uuid PRIMARY KEY DEFAULT uuidv7(),
    family_id          uuid NOT NULL,
    user_id            uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
    token_hash         bytea NOT NULL,
    csrf_token_hash    bytea NOT NULL,
    refresh_token_hash bytea NOT NULL,
    ip_address         inet,
    user_agent         text,
    created_at         timestamptz NOT NULL DEFAULT now(),
    -- Access token expiry (minutes).
    expires_at         timestamptz NOT NULL,
    -- Refresh token expiry (days); slides forward on every refresh.
    refresh_expires_at timestamptz NOT NULL,
    -- Hard limit for the whole family: the user must log in again after this.
    family_expires_at  timestamptz NOT NULL,
    revoked_at         timestamptz,
    replaced_by        uuid REFERENCES auth.sessions (id) ON DELETE SET NULL,
    client             auth.session_client NOT NULL,

    CONSTRAINT sessions_token_hash_length CHECK (octet_length(token_hash) = 32),
    CONSTRAINT sessions_csrf_hash_length CHECK (octet_length(csrf_token_hash) = 32),
    CONSTRAINT sessions_refresh_hash_length CHECK (octet_length(refresh_token_hash) = 32),
    CONSTRAINT sessions_expiry_order
        CHECK (created_at < expires_at AND expires_at <= refresh_expires_at
               AND refresh_expires_at <= family_expires_at),
    CONSTRAINT sessions_replaced_implies_revoked CHECK (replaced_by IS NULL OR revoked_at IS NOT NULL)
);

CREATE UNIQUE INDEX sessions_token_hash_key ON auth.sessions (token_hash);
CREATE UNIQUE INDEX sessions_refresh_token_hash_key ON auth.sessions (refresh_token_hash);
CREATE INDEX sessions_family_idx ON auth.sessions (family_id);
CREATE INDEX sessions_active_by_user_idx ON auth.sessions (user_id) WHERE revoked_at IS NULL;
CREATE INDEX sessions_refresh_expires_at_idx ON auth.sessions (refresh_expires_at);

-- Single-use tokens for account activation (invitation) and password reset.
CREATE TYPE auth.user_token_purpose AS ENUM ('activation', 'password_reset');

CREATE TABLE auth.user_tokens (
    id         uuid PRIMARY KEY DEFAULT uuidv7(),
    user_id    uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
    purpose    auth.user_token_purpose NOT NULL,
    token_hash bytea NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    expires_at timestamptz NOT NULL,
    used_at    timestamptz,

    CONSTRAINT user_tokens_hash_length CHECK (octet_length(token_hash) = 32),
    CONSTRAINT user_tokens_expiry_after_creation CHECK (expires_at > created_at)
);

CREATE UNIQUE INDEX user_tokens_token_hash_key ON auth.user_tokens (token_hash);
CREATE INDEX user_tokens_user_purpose_idx ON auth.user_tokens (user_id, purpose) WHERE used_at IS NULL;
CREATE INDEX user_tokens_expires_at_idx ON auth.user_tokens (expires_at);

-- ---------------------------------------------------------------------------
-- Two-factor authentication
-- ---------------------------------------------------------------------------

-- One TOTP secret per user. `enabled_at` is NULL while enrollment is pending
-- (secret issued, first code not yet confirmed); such a row has no effect on login.
CREATE TABLE auth.user_two_factor (
    user_id           uuid PRIMARY KEY REFERENCES auth.users (id) ON DELETE CASCADE,
    -- AES-256-GCM: version byte, 12-byte nonce, ciphertext + tag (see auth::two_factor::cipher).
    secret_ciphertext bytea NOT NULL,
    enabled_at        timestamptz,
    -- Last accepted 30-second time step: a code is never accepted twice.
    last_used_step    bigint,
    created_at        timestamptz NOT NULL DEFAULT now(),

    CONSTRAINT user_two_factor_ciphertext_length CHECK (octet_length(secret_ciphertext) > 29),
    CONSTRAINT user_two_factor_step_after_enable CHECK (last_used_step IS NULL OR enabled_at IS NOT NULL)
);

-- Single-use recovery codes; only a SHA-256 hash is stored (codes have 80 bits of entropy).
CREATE TABLE auth.recovery_codes (
    id         uuid PRIMARY KEY DEFAULT uuidv7(),
    user_id    uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
    code_hash  bytea NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    used_at    timestamptz,

    CONSTRAINT recovery_codes_hash_length CHECK (octet_length(code_hash) = 32)
);

CREATE UNIQUE INDEX recovery_codes_user_hash_key ON auth.recovery_codes (user_id, code_hash);

-- A login whose password was correct and that now waits for the second factor.
-- The client holds the token; only its hash is stored. Short-lived and attempt-limited.
CREATE TABLE auth.login_challenges (
    id         uuid PRIMARY KEY DEFAULT uuidv7(),
    user_id    uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
    token_hash bytea NOT NULL,
    client     auth.session_client NOT NULL,
    attempts   integer NOT NULL DEFAULT 0,
    created_at timestamptz NOT NULL DEFAULT now(),
    expires_at timestamptz NOT NULL,
    used_at    timestamptz,

    CONSTRAINT login_challenges_hash_length CHECK (octet_length(token_hash) = 32),
    CONSTRAINT login_challenges_attempts_non_negative CHECK (attempts >= 0),
    CONSTRAINT login_challenges_expiry_order CHECK (created_at < expires_at)
);

CREATE UNIQUE INDEX login_challenges_token_hash_key ON auth.login_challenges (token_hash);
-- Cleanup of expired challenges.
CREATE INDEX login_challenges_expires_idx ON auth.login_challenges (expires_at);
