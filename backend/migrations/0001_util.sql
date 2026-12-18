-- Schemas and the generic helper functions every other schema uses.

CREATE SCHEMA util;
CREATE SCHEMA auth;
CREATE SCHEMA workspaces;
CREATE SCHEMA tasks;
CREATE SCHEMA automations;
CREATE SCHEMA docs;
CREATE SCHEMA dashboards;
CREATE SCHEMA notifications;
CREATE SCHEMA sharing;
CREATE SCHEMA ops;
CREATE SCHEMA integrations;

-- Lava Up database schema.
--
-- PRE-RELEASE: this is the only migration. Until the first release, schema
-- changes are made by editing this file and resetting the development database
-- (see README, "Development environment"). After the first release this file is
-- frozen and every change is a new, numbered migration.

-- ---------------------------------------------------------------------------
-- Shared helpers and types
-- ---------------------------------------------------------------------------

CREATE FUNCTION util.set_updated_at() RETURNS trigger AS $$
BEGIN
    NEW.updated_at = now();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

-- Whether every value is greater than the one before (ascending, no duplicates).
CREATE FUNCTION util.is_strictly_ascending(list integer[]) RETURNS boolean
LANGUAGE sql IMMUTABLE AS $$
    SELECT coalesce(bool_and(pair.value > pair.previous), true)
    FROM (
        SELECT value, lag(value) OVER (ORDER BY ordinality) AS previous
        FROM unnest(list) WITH ORDINALITY AS item (value, ordinality)
    ) pair
    WHERE pair.previous IS NOT NULL
$$;
