#!/usr/bin/env bash
# Local database backup: a pg_dump custom-format archive of the Compose
# Postgres, written to BACKUP_DIR (default ./backups) and pruned after
# BACKUP_KEEP_DAYS (default 14). Schedule it with cron or a systemd timer.
#
#   scripts/postgres-backup.sh
#   BACKUP_DIR=/srv/lavaup/backups BACKUP_KEEP_DAYS=30 scripts/postgres-backup.sh
#
# Attachments live in the S3 bucket; back that up with the storage provider's
# own versioning/replication. The OneDrive job (Week 23k) covers both.
set -euo pipefail

cd "$(dirname "$0")/.."
backup_dir="${BACKUP_DIR:-./backups}"
keep_days="${BACKUP_KEEP_DAYS:-14}"
database="${POSTGRES_DB:-lavaup}"
user="${POSTGRES_USER:-lavaup}"
stamp="$(date -u +%Y%m%dT%H%M%SZ)"
target="${backup_dir}/lavaup-${stamp}.dump"

mkdir -p "${backup_dir}"
umask 077
# pg_dump runs inside the postgres container, so its version always matches the server.
docker compose exec -T postgres pg_dump --format=custom --no-owner --no-privileges \
  --username="${user}" --dbname="${database}" > "${target}.partial"
mv "${target}.partial" "${target}"
echo "backup written: ${target} ($(wc -c < "${target}" | tr -d ' ') bytes)"

find "${backup_dir}" -name 'lavaup-*.dump' -type f -mtime "+${keep_days}" -print -delete
