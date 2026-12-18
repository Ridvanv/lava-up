-- Every space gets its own chat channel, created with the space and opened by a message from the
-- system. Members of the space join it automatically. AI features read their provider and API key
-- from workspace settings (the key is stored encrypted, like the GitHub token).

-- Messages written by Lava Up itself (welcome messages, generated documents), not by a person.
ALTER TABLE chat.messages ADD COLUMN is_system boolean NOT NULL DEFAULT false;

-- The channel that belongs to a space: one per space, created with it.
ALTER TABLE chat.channels ADD COLUMN is_default boolean NOT NULL DEFAULT false;
ALTER TABLE chat.channels
    ADD CONSTRAINT channels_default_needs_space
        CHECK (NOT is_default OR (kind = 'channel' AND workspace_id IS NOT NULL AND NOT is_private));
CREATE UNIQUE INDEX channels_space_default_key
    ON chat.channels (workspace_id) WHERE is_default AND archived_at IS NULL;

CREATE FUNCTION chat.space_welcome(channel_name text) RETURNS text
LANGUAGE sql IMMUTABLE AS $$
    SELECT 'Welcome to #' || channel_name || '! This channel was created together with the space. '
        || 'Use it for updates, questions and announcements: everyone in the space can read along, '
        || 'and documents Lava Up generates for this space are posted here too.'
$$;

-- Creates a space's channel with its welcome message; the creator joins it.
CREATE FUNCTION chat.create_space_channel() RETURNS trigger
LANGUAGE plpgsql AS $$
DECLARE
    channel uuid;
    channel_name text := left(btrim(NEW.name), 80);
BEGIN
    INSERT INTO chat.channels (kind, workspace_id, name, topic, is_private, created_by, is_default)
    VALUES ('channel', NEW.id, channel_name,
            'Updates, questions and announcements for ' || left(btrim(NEW.name), 100) || '.',
            false, NEW.created_by, true)
    RETURNING id INTO channel;
    INSERT INTO chat.messages (channel_id, author_id, body, is_system)
    VALUES (channel, NULL, chat.space_welcome(channel_name), true);
    IF NEW.created_by IS NOT NULL THEN
        INSERT INTO chat.channel_members (channel_id, user_id)
        VALUES (channel, NEW.created_by) ON CONFLICT DO NOTHING;
    END IF;
    RETURN NEW;
END
$$;

CREATE TRIGGER workspaces_create_channel
    AFTER INSERT ON workspaces.workspaces
    FOR EACH ROW EXECUTE FUNCTION chat.create_space_channel();

-- Someone added to a space joins its channel.
CREATE FUNCTION chat.join_space_channel() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    INSERT INTO chat.channel_members (channel_id, user_id)
    SELECT channel.id, NEW.user_id FROM chat.channels channel
    WHERE channel.workspace_id = NEW.workspace_id AND channel.is_default
      AND channel.archived_at IS NULL
    ON CONFLICT DO NOTHING;
    RETURN NEW;
END
$$;

CREATE TRIGGER workspace_members_join_channel
    AFTER INSERT ON workspaces.workspace_members
    FOR EACH ROW EXECUTE FUNCTION chat.join_space_channel();

-- Existing spaces: a public channel with the space's name becomes its channel; the others get a
-- new one. Each new channel gets the welcome message and the space's members.
UPDATE chat.channels channel SET is_default = true
FROM workspaces.workspaces space
WHERE channel.workspace_id = space.id AND channel.kind = 'channel' AND NOT channel.is_private
  AND channel.archived_at IS NULL AND lower(channel.name) = lower(left(btrim(space.name), 80));

WITH created AS (
    INSERT INTO chat.channels (kind, workspace_id, name, topic, is_private, created_by, is_default)
    SELECT 'channel', space.id, left(btrim(space.name), 80),
           'Updates, questions and announcements for ' || left(btrim(space.name), 100) || '.',
           false, space.created_by, true
    FROM workspaces.workspaces space
    WHERE NOT EXISTS (
        SELECT 1 FROM chat.channels channel
        WHERE channel.workspace_id = space.id AND channel.is_default AND channel.archived_at IS NULL)
    RETURNING id, name
)
INSERT INTO chat.messages (channel_id, author_id, body, is_system)
SELECT id, NULL, chat.space_welcome(name), true FROM created;

INSERT INTO chat.channel_members (channel_id, user_id)
SELECT channel.id, member.user_id
FROM chat.channels channel
JOIN workspaces.workspace_members member ON member.workspace_id = channel.workspace_id
WHERE channel.is_default
ON CONFLICT DO NOTHING;

-- The AI provider for the whole workspace: Anthropic (Claude) or OpenAI, an optional model
-- override, and the API key as an AES-256-GCM ciphertext (never returned by the API).
CREATE TABLE integrations.ai_settings (
    singleton          boolean PRIMARY KEY DEFAULT true CHECK (singleton),
    provider           text NOT NULL CHECK (provider IN ('anthropic', 'openai')),
    model              text CHECK (model IS NULL OR char_length(btrim(model)) BETWEEN 1 AND 100),
    api_key_ciphertext bytea,
    api_key_hint       text CHECK (api_key_hint IS NULL OR char_length(api_key_hint) <= 8),
    updated_at         timestamptz NOT NULL DEFAULT now(),
    updated_by         uuid REFERENCES auth.users (id) ON DELETE SET NULL,
    CONSTRAINT ai_settings_key_pair CHECK ((api_key_ciphertext IS NULL) = (api_key_hint IS NULL))
);
