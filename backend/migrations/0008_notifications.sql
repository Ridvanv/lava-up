-- In-app notifications and mobile push devices.

-- Week 20: stored in-app notifications. REST is the source of truth for the
-- list and read state; the live RPC stream only hints that one was created.
CREATE TYPE notifications.notification_kind AS ENUM (
    'task_assigned',
    'task_status_changed',
    'comment_created',
    'mention_created',
    'sprint_started',
    'sprint_completed',
    'checklist_item_assigned',
    'recurring_occurrence_created',
    'timer_reminder',
    'automation_triggered'
);

CREATE TABLE notifications.notifications (
    id           uuid PRIMARY KEY DEFAULT uuidv7(),
    user_id      uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
    workspace_id uuid NOT NULL REFERENCES workspaces.workspaces (id) ON DELETE CASCADE,
    kind         notifications.notification_kind NOT NULL,
    -- `task`, `sprint` or `checklist_item`; a hint for the client, never a URL.
    resource_type text NOT NULL,
    resource_id  uuid NOT NULL,
    actor_id     uuid REFERENCES auth.users (id) ON DELETE SET NULL,
    title        text NOT NULL,
    body         text,
    created_at   timestamptz NOT NULL DEFAULT now(),
    read_at      timestamptz,

    CONSTRAINT notifications_title_length CHECK (char_length(btrim(title)) BETWEEN 1 AND 200),
    CONSTRAINT notifications_body_length CHECK (body IS NULL OR char_length(body) <= 2000),
    CONSTRAINT notifications_resource_type CHECK
        (resource_type IN ('task', 'sprint', 'checklist_item', 'page'))
);
-- Keyset list and "unread" count, both scoped to one user.
CREATE INDEX notifications_user_id_idx ON notifications.notifications (user_id, id DESC);
CREATE INDEX notifications_unread_idx ON notifications.notifications (user_id, created_at DESC)
    WHERE read_at IS NULL;

-- ---- Week 23o: Mobile push preparation (FCM, best-effort, data-only) ----

CREATE TYPE notifications.push_platform AS ENUM ('android', 'ios');

CREATE TABLE notifications.user_push_preferences (
    user_id      uuid PRIMARY KEY REFERENCES auth.users (id) ON DELETE CASCADE,
    push_enabled boolean NOT NULL DEFAULT false,
    updated_at   timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE notifications.push_devices (
    id             uuid PRIMARY KEY DEFAULT uuidv7(),
    user_id        uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
    platform       notifications.push_platform NOT NULL,
    token          text NOT NULL CHECK (char_length(token) BETWEEN 1 AND 4096),
    app_id         text CHECK (app_id IS NULL OR char_length(app_id) <= 255),
    device_name    text CHECK (device_name IS NULL OR char_length(device_name) <= 255),
    created_at     timestamptz NOT NULL DEFAULT now(),
    updated_at     timestamptz NOT NULL DEFAULT now(),
    last_seen_at   timestamptz NOT NULL DEFAULT now(),
    invalidated_at timestamptz,
    -- A provider token identifies one app install. It belongs to whichever
    -- account registered it last, so a shared or handed-over device never
    -- receives pushes for the previous account.
    UNIQUE (token)
);

CREATE INDEX push_devices_user_active_idx
    ON notifications.push_devices (user_id, updated_at DESC)
    WHERE invalidated_at IS NULL;
