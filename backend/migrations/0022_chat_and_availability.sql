-- Chat: channels for everyone or for one space, private channels and direct messages.
-- Messages carry structured mentions (users, tasks, sprints, docs, lists, GitHub refs, links)
-- so clients render them as chips. Live delivery reuses the one event stream.
CREATE SCHEMA chat;

CREATE TYPE chat.channel_kind AS ENUM ('channel', 'direct');

CREATE TABLE chat.channels (
    id           uuid PRIMARY KEY DEFAULT uuidv7(),
    kind         chat.channel_kind NOT NULL DEFAULT 'channel',
    -- The space a channel belongs to; NULL means everyone in the organization.
    workspace_id uuid REFERENCES workspaces.workspaces (id) ON DELETE CASCADE,
    name         text,
    topic        text,
    is_private   boolean NOT NULL DEFAULT false,
    -- `smaller-uuid:larger-uuid` for a direct conversation, so each pair has one.
    direct_key   text UNIQUE,
    created_by   uuid REFERENCES auth.users (id) ON DELETE SET NULL,
    created_at   timestamptz NOT NULL DEFAULT now(),
    updated_at   timestamptz NOT NULL DEFAULT now(),
    archived_at  timestamptz,
    CONSTRAINT channels_name_length
        CHECK (name IS NULL OR char_length(btrim(name)) BETWEEN 1 AND 80),
    CONSTRAINT channels_topic_length CHECK (topic IS NULL OR char_length(topic) <= 250),
    CONSTRAINT channels_kind_shape CHECK (
        (kind = 'channel' AND name IS NOT NULL AND direct_key IS NULL)
        OR (kind = 'direct' AND name IS NULL AND direct_key IS NOT NULL
            AND workspace_id IS NULL AND is_private)
    )
);

CREATE UNIQUE INDEX channels_active_name_key
    ON chat.channels (COALESCE(workspace_id, '00000000-0000-0000-0000-000000000000'::uuid), lower(name))
    WHERE kind = 'channel' AND archived_at IS NULL;

CREATE TABLE chat.channel_members (
    channel_id   uuid NOT NULL REFERENCES chat.channels (id) ON DELETE CASCADE,
    user_id      uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
    joined_at    timestamptz NOT NULL DEFAULT now(),
    last_read_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (channel_id, user_id)
);

CREATE INDEX channel_members_user_idx ON chat.channel_members (user_id, channel_id);

CREATE TABLE chat.messages (
    id         uuid PRIMARY KEY DEFAULT uuidv7(),
    channel_id uuid NOT NULL REFERENCES chat.channels (id) ON DELETE CASCADE,
    author_id  uuid REFERENCES auth.users (id) ON DELETE SET NULL,
    -- A reply in a thread; NULL for a message in the channel itself.
    parent_id  uuid REFERENCES chat.messages (id) ON DELETE CASCADE,
    body       text NOT NULL,
    mentions   jsonb NOT NULL DEFAULT '[]'::jsonb,
    created_at timestamptz NOT NULL DEFAULT now(),
    edited_at  timestamptz,
    deleted_at timestamptz,
    CONSTRAINT messages_body_length CHECK (char_length(body) BETWEEN 1 AND 8000),
    CONSTRAINT messages_mentions_array
        CHECK (jsonb_typeof(mentions) = 'array' AND jsonb_array_length(mentions) <= 50)
);

CREATE INDEX messages_channel_idx ON chat.messages (channel_id, id DESC) WHERE parent_id IS NULL;
CREATE INDEX messages_thread_idx ON chat.messages (parent_id, id) WHERE parent_id IS NOT NULL;

-- Availability for the planner: which weekdays a member works (bit 0 = Monday ... bit 6 =
-- Sunday; 31 = Monday to Friday), and their time off.
ALTER TABLE workspaces.workspace_members
    ADD COLUMN work_days smallint NOT NULL DEFAULT 31,
    ADD CONSTRAINT workspace_members_work_days_range CHECK (work_days BETWEEN 0 AND 127);

CREATE TYPE workspaces.time_off_kind AS ENUM ('vacation', 'sick', 'holiday', 'other');

CREATE TABLE workspaces.time_off (
    id         uuid PRIMARY KEY DEFAULT uuidv7(),
    user_id    uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
    start_date date NOT NULL,
    end_date   date NOT NULL,
    kind       workspaces.time_off_kind NOT NULL DEFAULT 'vacation',
    note       text,
    created_by uuid REFERENCES auth.users (id) ON DELETE SET NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT time_off_order CHECK (end_date >= start_date),
    CONSTRAINT time_off_span CHECK (end_date - start_date <= 366),
    CONSTRAINT time_off_note_length CHECK (note IS NULL OR char_length(note) <= 200)
);

CREATE INDEX time_off_range_idx ON workspaces.time_off (start_date, end_date);
CREATE INDEX time_off_user_idx ON workspaces.time_off (user_id, start_date);
