SELECT EXTRACT(EPOCH FROM now() - pg_postmaster_start_time())::bigint AS "seconds!"
