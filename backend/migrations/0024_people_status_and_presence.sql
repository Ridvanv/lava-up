-- People: a status anyone in the organization sees (an emoji and a short text, optionally
-- cleared at a set time), a short description, the person's time zone for "local time",
-- and when the app last heard from them (online = within the last two minutes).
ALTER TABLE auth.users
    ADD COLUMN status_emoji      text,
    ADD COLUMN status_text       text,
    ADD COLUMN status_expires_at timestamptz,
    ADD COLUMN description       text,
    ADD COLUMN time_zone         text,
    ADD COLUMN last_seen_at      timestamptz,
    ADD CONSTRAINT users_status_emoji_length
        CHECK (status_emoji IS NULL OR char_length(status_emoji) BETWEEN 1 AND 32),
    ADD CONSTRAINT users_status_text_length
        CHECK (status_text IS NULL OR char_length(status_text) <= 100),
    ADD CONSTRAINT users_status_not_empty
        CHECK ((status_emoji IS NULL AND status_text IS NULL) OR status_emoji IS NOT NULL OR status_text IS NOT NULL),
    ADD CONSTRAINT users_description_length
        CHECK (description IS NULL OR char_length(description) <= 280),
    ADD CONSTRAINT users_time_zone_length
        CHECK (time_zone IS NULL OR char_length(time_zone) BETWEEN 1 AND 64);

-- A person's recent activity across the tasks the viewer can see.
CREATE INDEX task_activity_actor_idx ON tasks.task_activity (actor_id, id DESC) WHERE actor_id IS NOT NULL;
CREATE INDEX task_comments_author_idx ON tasks.task_comments (author_id, id DESC) WHERE author_id IS NOT NULL;
