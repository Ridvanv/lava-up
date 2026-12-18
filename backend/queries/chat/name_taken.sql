SELECT EXISTS (
    SELECT 1 FROM chat.channels
    WHERE kind = 'channel' AND archived_at IS NULL AND id IS DISTINCT FROM $3
      AND workspace_id IS NOT DISTINCT FROM $1 AND lower(name) = lower($2)
) AS "taken!"
