-- Group automations and their run history.

-- ---------------------------------------------------------------------------
-- Week 22 automations: typed rules owned by a group
-- ---------------------------------------------------------------------------

CREATE TYPE automations.automation_outcome AS ENUM ('succeeded', 'failed', 'skipped');

CREATE TABLE automations.automations (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    group_id    uuid NOT NULL REFERENCES workspaces.groups (id) ON DELETE CASCADE,
    name        text NOT NULL,
    enabled     boolean NOT NULL DEFAULT true,
    -- Written only from the Rust `AutomationConfig` type (see automations/config).
    trigger     jsonb NOT NULL,
    conditions  jsonb NOT NULL,
    actions     jsonb NOT NULL,
    -- High-water mark of activity this rule has seen; delivery filtering uses
    -- the rule's creation time and the runs table's idempotency keys.
    checkpoint  uuid,
    version     integer NOT NULL DEFAULT 1,
    created_by  uuid REFERENCES auth.users (id),
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now(),

    CONSTRAINT automations_name_length CHECK (char_length(btrim(name)) BETWEEN 1 AND 100),
    CONSTRAINT automations_trigger_is_object CHECK (jsonb_typeof(trigger) = 'object'),
    CONSTRAINT automations_conditions_are_array CHECK (jsonb_typeof(conditions) = 'array'),
    CONSTRAINT automations_actions_are_array CHECK (jsonb_typeof(actions) = 'array'),
    CONSTRAINT automations_version_positive CHECK (version > 0)
);

CREATE UNIQUE INDEX automations_name_key ON automations.automations (group_id, lower(name));

-- The group lock in the service makes the count deterministic for a caller;
-- this trigger keeps the same bound for any other writer.
CREATE FUNCTION automations.enforce_automation_group_limit() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF (SELECT count(*) FROM automations.automations WHERE group_id = NEW.group_id) >= 50 THEN
        RAISE EXCEPTION 'a group may have at most 50 automations'
            USING ERRCODE = '23514';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER automations_group_limit
    BEFORE INSERT ON automations.automations
    FOR EACH ROW EXECUTE FUNCTION automations.enforce_automation_group_limit();

CREATE TRIGGER automations_set_updated_at
    BEFORE UPDATE ON automations.automations
    FOR EACH ROW EXECUTE FUNCTION util.set_updated_at();

CREATE INDEX automations_group_enabled_idx ON automations.automations (group_id, enabled, id);

-- One attempt to run one rule for one triggering event. Kept for 90 days.
CREATE TABLE automations.automation_runs (
    id                 uuid PRIMARY KEY DEFAULT uuidv7(),
    automation_id      uuid NOT NULL REFERENCES automations.automations (id) ON DELETE CASCADE,
    task_id            uuid NOT NULL REFERENCES tasks.tasks (id) ON DELETE CASCADE,
    source_activity_id uuid REFERENCES tasks.task_activity (id) ON DELETE SET NULL,
    -- Unique per trigger event, including due-date scans (which have no activity).
    idempotency_key    text NOT NULL,
    chain_depth        integer NOT NULL DEFAULT 0,
    outcome            automations.automation_outcome NOT NULL,
    error              text,
    started_at         timestamptz NOT NULL DEFAULT clock_timestamp(),
    finished_at        timestamptz NOT NULL DEFAULT clock_timestamp(),

    CONSTRAINT automation_runs_key_length CHECK (char_length(idempotency_key) BETWEEN 1 AND 200),
    CONSTRAINT automation_runs_depth_non_negative CHECK (chain_depth >= 0),
    CONSTRAINT automation_runs_error_absent CHECK (
        (outcome = 'succeeded') = (error IS NULL)),
    CONSTRAINT automation_runs_finished CHECK (finished_at >= started_at),
    CONSTRAINT automation_runs_idempotency_key UNIQUE (automation_id, idempotency_key)
);

CREATE INDEX automation_runs_automation_idx ON automations.automation_runs (automation_id, id DESC);
CREATE INDEX automation_runs_task_idx ON automations.automation_runs (task_id, id DESC);
CREATE INDEX automation_runs_retention_idx ON automations.automation_runs (finished_at);

-- Every task change wakes the automation worker. The job key is the activity
-- id, so a duplicate enqueue (or a retried transaction) cannot run twice. The
-- handler reads the activity's group and chain depth from the row itself.
CREATE FUNCTION automations.enqueue_automation_activity() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    INSERT INTO ops.jobs (kind, payload, unique_key, run_at)
    VALUES ('automation_activity',
            jsonb_build_object('activity_id', NEW.id),
            'automation-activity:' || NEW.id::text,
            NEW.occurred_at)
    ON CONFLICT (unique_key) DO NOTHING;
    RETURN NEW;
END;
$$;

CREATE TRIGGER task_activity_automation_job
    AFTER INSERT ON tasks.task_activity
    FOR EACH ROW EXECUTE FUNCTION automations.enqueue_automation_activity();
-- Created here because automations come after tasks.
ALTER TABLE tasks.task_activity ADD CONSTRAINT task_activity_automation_id_fkey
    FOREIGN KEY (automation_id) REFERENCES automations.automations (id) ON DELETE SET NULL;
