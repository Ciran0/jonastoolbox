#!/usr/bin/env bash
# Forced command for the `deploy` SSH key (see RUNBOOK.md): the key can only run
# `deploy.sh <environment> <tag>`, nothing else.
set -euo pipefail
read -r -a args <<< "${SSH_ORIGINAL_COMMAND:-}"
[[ "${#args[@]}" -eq 3 && "${args[0]}" == deploy ]] || { echo "usage: deploy <environment> <tag>" >&2; exit 2; }
exec /srv/jonastoolbox/deploy.sh "${args[1]}" "${args[2]}"
