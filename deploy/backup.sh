#!/usr/bin/env bash
# Backs up the production database.
#
#   backup.sh nightly|manual   consistent copy + encrypted off-site upload (rustic), as root
#   backup.sh pre-deploy       consistent local copy only (called by deploy.sh as `deploy`)
#
# The copy is made by the running app (`jt-server backup`, SQLite VACUUM INTO), so it is
# consistent while students use the site. The pre-deploy copy stays on the server
# (backups/jonastoolbox-pre-deploy.sqlite) for a quick restore after a bad release; the
# nightly run uploads the latest copy with rustic (https://rustic.cli.rs), whose repository
# and password live in /root/.config/rustic/rustic.toml (see RUNBOOK.md).
set -euo pipefail
cd "$(dirname "$0")"
label="${1:-nightly}"

if [[ -z "$(docker compose --env-file tags.env ps --status running -q app-prod)" ]]; then
  # First production deploy: nothing to back up yet.
  echo "app-prod is not running: nothing to back up"
  exit 0
fi

if [[ "$label" == pre-deploy ]]; then
  docker compose --env-file tags.env exec -T app-prod jt-server backup /backups/jonastoolbox-pre-deploy.sqlite
  echo "pre-deploy copy done (backups/jonastoolbox-pre-deploy.sqlite)"
  exit 0
fi

docker compose --env-file tags.env exec -T app-prod jt-server backup /backups/jonastoolbox.sqlite
rustic backup --tag "$label" backups/jonastoolbox.sqlite
rustic forget --keep-daily 30 --keep-monthly 12 --prune
echo "backup done ($label)"
