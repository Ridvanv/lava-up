SELECT EXISTS (
    SELECT 1 FROM sharing.shares
    WHERE id = $1 AND revoked_at IS NULL
      AND (expires_at IS NULL OR expires_at > now())
) AS "active!"
