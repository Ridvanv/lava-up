-- Sprints can be shared (a read-only public page of the sprint and its tasks).
-- On its own migration: a new enum value cannot be used in the transaction that adds it.
ALTER TYPE sharing.share_resource_type ADD VALUE IF NOT EXISTS 'sprint';
