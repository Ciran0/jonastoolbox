#!/usr/bin/env bash
# Backs up the production database: consistent copy, then encrypted off-site upload
# with rustic (https://rustic.cli.rs). Run nightly by cron and before each deploy.
#
#   backup.sh [label]
#
# Needs /root/.config/rustic/rustic.toml (repository + password), see RUNBOOK.md.
set -euo pipefail
cd "$(dirname "$0")"
label="${1:-nightly}"

docker compose --env-file tags.env exec -T app-prod jt-server backup /backups/jonastoolbox.sqlite
rustic backup --tag "$label" backups/jonastoolbox.sqlite
rustic forget --keep-daily 30 --keep-monthly 12 --prune
echo "backup done ($label)"
