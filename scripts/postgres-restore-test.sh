#!/usr/bin/env bash
# Restore test: loads a backup into a throwaway database next to the real one,
# checks that the schema and the row counts of core tables match the source,
# then drops the throwaway database. The live database is only read.
#
#   scripts/postgres-restore-test.sh backups/lavaup-20261128T120000Z.dump
set -euo pipefail

cd "$(dirname "$0")/.."
dump="${1:?usage: $0 <backup.dump>}"
database="${POSTGRES_DB:-lavaup}"
user="${POSTGRES_USER:-lavaup}"
scratch="lavaup_restore_check"
psql_in() { docker compose exec -T postgres psql --username="${user}" --no-psqlrc -qtA "$@"; }

cleanup() { psql_in --dbname=postgres -c "DROP DATABASE IF EXISTS ${scratch}" >/dev/null; }
trap cleanup EXIT

cleanup
psql_in --dbname=postgres -c "CREATE DATABASE ${scratch}" >/dev/null
docker compose exec -T postgres pg_restore --no-owner --no-privileges --exit-on-error \
  --username="${user}" --dbname="${scratch}" < "${dump}"

counts="SELECT string_agg(name || '=' || rows, ' ' ORDER BY name) FROM (
  SELECT 'users' AS name, count(*) AS rows FROM auth.users UNION ALL
  SELECT 'workspaces', count(*) FROM workspaces.workspaces UNION ALL
  SELECT 'tasks', count(*) FROM tasks.tasks UNION ALL
  SELECT 'doc_pages', count(*) FROM docs.doc_pages UNION ALL
  SELECT 'notifications', count(*) FROM notifications.notifications UNION ALL
  SELECT 'migrations', count(*) FROM _sqlx_migrations) AS counts"
tables="SELECT count(*) FROM information_schema.tables WHERE table_type = 'BASE TABLE' AND table_schema NOT IN ('pg_catalog', 'information_schema')"

source_counts="$(psql_in --dbname="${database}" -c "${counts}")"
restored_counts="$(psql_in --dbname="${scratch}" -c "${counts}")"
source_tables="$(psql_in --dbname="${database}" -c "${tables}")"
restored_tables="$(psql_in --dbname="${scratch}" -c "${tables}")"

echo "source:   tables=${source_tables} ${source_counts}"
echo "restored: tables=${restored_tables} ${restored_counts}"
if [[ "${source_counts}" != "${restored_counts}" || "${source_tables}" != "${restored_tables}" ]]; then
  echo "restore test FAILED (the database may have changed since the backup was taken)" >&2
  exit 1
fi
echo "restore test passed"
