-- Audit log, background jobs and backup runs.

-- ---------------------------------------------------------------------------
-- Audit log (last: it references users, workspaces and groups)
-- ---------------------------------------------------------------------------

CREATE TYPE ops.audit_action AS ENUM (
    -- Accounts and sessions
    'user_invited',
    'user_activated',
    'user_role_changed',
    'user_deactivated',
    'user_reactivated',
    'sessions_revoked',
    'password_changed',
    'password_reset',
    'account_locked',
    'refresh_token_reused',
    -- Workspaces
    'workspace_created',
    'workspace_updated',
    'workspace_archived',
    'workspace_restored',
    'workspace_member_added',
    'workspace_member_removed',
    -- Two-factor authentication
    'two_factor_enabled',
    'two_factor_disabled',
    'two_factor_reset',
    'recovery_code_used',
    'recovery_codes_regenerated',
    -- Groups
    'group_created',
    'group_updated',
    'group_archived',
    'group_restored',
    'group_member_added',
    'group_member_removed',
    -- Weeks 23d/23e: hierarchy
    'workspace_folder_created',
    'workspace_folder_updated',
    'workspace_folder_archived',
    'workspace_folder_restored',
    'group_folder_changed',
    'task_list_link_created',
    'task_list_link_removed',
    -- Weeks 23a/23b: sharing
    'share_link_created',
    'share_link_revoked',
    'share_grant_created',
    'share_grant_revoked',
    -- Week 23c: granular access
    'workspace_member_role_changed',
    'field_visibility_changed',
    'feature_gate_changed',
    -- Week 23g: todo lists and templates
    'todo_list_created',
    'todo_list_updated',
    'todo_list_archived',
    'todo_list_restored',
    'todo_item_created',
    'todo_item_updated',
    'todo_item_deleted',
    'template_created',
    'template_updated',
    'template_archived',
    'template_restored',
    'template_instantiated',
    'github_branch_linked',
    'github_branch_unlinked',
    'github_branch_created',
    'github_webhook_received',
    'onedrive_backup_started',
    'onedrive_backup_completed',
    'onedrive_backup_failed'
);

-- Append-only record of who did what to which account, and from where.
-- Users are never deleted (only deactivated), so the foreign keys use the default
-- NO ACTION: deleting a user with audit history fails instead of erasing it.
CREATE TABLE ops.audit_events (
    id             uuid PRIMARY KEY DEFAULT uuidv7(),
    occurred_at    timestamptz NOT NULL DEFAULT now(),
    action         ops.audit_action NOT NULL,
    -- NULL when no logged-in user caused the event (lockout, password reset link, CLI).
    actor_id       uuid REFERENCES auth.users (id),
    target_user_id uuid REFERENCES auth.users (id),
    ip_address     inet,
    -- Small, action-specific facts (e.g. old and new role). Never secrets.
    details        jsonb NOT NULL DEFAULT '{}'::jsonb,
    -- Which workspace or group the event concerns, if any.
    workspace_id   uuid REFERENCES workspaces.workspaces (id),
    group_id       uuid REFERENCES workspaces.groups (id),

    CONSTRAINT audit_events_details_is_object CHECK (jsonb_typeof(details) = 'object')
);

-- Listing is newest first by id (UUIDv7, time-ordered), so the primary key
-- serves the unfiltered list; these serve the filters.
CREATE INDEX audit_events_target_idx ON ops.audit_events (target_user_id, id DESC);
CREATE INDEX audit_events_actor_idx ON ops.audit_events (actor_id, id DESC);
CREATE INDEX audit_events_workspace_idx ON ops.audit_events (workspace_id, id DESC);
CREATE INDEX audit_events_group_idx ON ops.audit_events (group_id, id DESC);

CREATE FUNCTION ops.audit_events_append_only() RETURNS trigger AS $$
BEGIN
    RAISE EXCEPTION 'audit_events is append-only';
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER audit_events_no_update_or_delete
    BEFORE UPDATE OR DELETE ON ops.audit_events
    FOR EACH ROW EXECUTE FUNCTION ops.audit_events_append_only();

-- Background jobs, run by the in-process worker (see the jobs module). A job
-- is claimed with a lease, so a crashed worker's job is picked up again.
CREATE TYPE ops.job_kind AS ENUM (
    'recurrence_occurrence', 'timer_reminder', 'automation_activity',
    'automation_due_date', 'doc_page_sync', 'onedrive_backup'
);
CREATE TYPE ops.job_status AS ENUM ('queued', 'succeeded', 'failed');

CREATE TABLE ops.jobs (
    id           uuid PRIMARY KEY DEFAULT uuidv7(),
    kind         ops.job_kind NOT NULL,
    -- Typed by `kind` in Rust; always a JSON object.
    payload      jsonb NOT NULL,
    -- Idempotency: a job with the same key is enqueued once, ever.
    unique_key   text NOT NULL UNIQUE,
    status       ops.job_status NOT NULL DEFAULT 'queued',
    run_at       timestamptz NOT NULL,
    attempts     integer NOT NULL DEFAULT 0,
    max_attempts integer NOT NULL DEFAULT 5,
    -- Set while a worker runs the job; an expired lease makes it claimable again.
    locked_until timestamptz,
    last_error   text,
    created_at   timestamptz NOT NULL DEFAULT now(),
    finished_at  timestamptz,

    CONSTRAINT jobs_payload_is_object CHECK (jsonb_typeof(payload) = 'object'),
    CONSTRAINT jobs_unique_key_length CHECK (char_length(unique_key) BETWEEN 1 AND 200),
    CONSTRAINT jobs_attempts CHECK (attempts >= 0 AND max_attempts BETWEEN 1 AND 20),
    CONSTRAINT jobs_finished CHECK ((status = 'queued') = (finished_at IS NULL))
);
-- The worker's claim: due queued jobs.
CREATE INDEX jobs_due_idx ON ops.jobs (run_at) WHERE status = 'queued';

-- ---- Week 23k: OneDrive backup ----

CREATE TABLE ops.backup_runs (
    id           uuid PRIMARY KEY,
    kind         text NOT NULL CHECK (kind IN ('onedrive')),
    status       text NOT NULL CHECK (status IN ('running','succeeded','failed')),
    started_at   timestamptz NOT NULL DEFAULT now(),
    finished_at  timestamptz,
    object_name  text,
    bytes        bigint CHECK (bytes IS NULL OR bytes >= 0),
    error        text,
    details      jsonb NOT NULL DEFAULT '{}'::jsonb
);
CREATE INDEX backup_runs_started_idx ON ops.backup_runs (started_at DESC, id DESC);
-- At most one backup of a kind runs at a time (manual and scheduled runs
-- share it); runs interrupted by a crash are failed after a timeout first.
CREATE UNIQUE INDEX backup_runs_one_running_idx ON ops.backup_runs (kind) WHERE status = 'running';
