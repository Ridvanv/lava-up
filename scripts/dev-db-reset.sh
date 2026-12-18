#!/usr/bin/env bash
# Empties the development database (all data is lost), Mailpit and the Redis
# rate-limit counters, then restarts the backend so it migrates and recreates
# the development admin. Never point this at anything but the local stack.
set -euo pipefail
cd "$(dirname "$0")/.."

database="${POSTGRES_DB:-lavaup}"
user="${POSTGRES_USER:-lavaup}"

docker compose up -d --wait postgres redis mailpit storage >/dev/null
docker compose stop backend >/dev/null 2>&1 || true
docker compose exec -T postgres psql -U "$user" -d postgres -v ON_ERROR_STOP=1 -q \
  -c "DROP DATABASE IF EXISTS \"$database\" WITH (FORCE)" -c "CREATE DATABASE \"$database\""
docker compose exec -T redis redis-cli FLUSHALL >/dev/null
curl -fsS -X DELETE "http://localhost:8025/api/v1/messages" >/dev/null
docker compose up -d --wait backend >/dev/null
echo "development database reset; backend is healthy"
