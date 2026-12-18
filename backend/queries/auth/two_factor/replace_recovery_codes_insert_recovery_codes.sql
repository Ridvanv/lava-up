INSERT INTO auth.recovery_codes (user_id, code_hash) SELECT $1, hash FROM UNNEST($2::bytea[]) AS hash
