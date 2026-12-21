#!/usr/bin/env bash
# Deploys an image tag to one environment, with health check and automatic rollback.
#
#   deploy.sh <dev|staging|production> <image-tag>
#
# Called by GitHub Actions over SSH through ssh-deploy.sh (forced command), or by hand.
set -euo pipefail
cd "$(dirname "$0")"

env_name="${1:?environment}"
tag="${2:?image tag}"
[[ "$tag" =~ ^[A-Za-z0-9._-]{1,64}$ ]] || { echo "invalid tag: $tag" >&2; exit 2; }
case "$env_name" in
  dev)        service=app-dev;     var=DEV_TAG ;;
  staging)    service=app-staging; var=STAGING_TAG ;;
  production) service=app-prod;    var=PROD_TAG ;;
  *) echo "unknown environment: $env_name" >&2; exit 2 ;;
esac

touch tags.env
previous="$(grep "^$var=" tags.env | cut -d= -f2 || true)"

set_tag() {
  grep -v "^$var=" tags.env > tags.env.tmp || true
  echo "$var=$1" >> tags.env.tmp
  mv tags.env.tmp tags.env
}

healthy() {
  for _ in $(seq 1 30); do
    if docker compose --env-file tags.env exec -T "$service" curl -fs http://127.0.0.1:3000/health >/dev/null 2>&1; then
      return 0
    fi
    sleep 2
  done
  return 1
}

if [[ "$env_name" == production ]]; then
  ./backup.sh pre-deploy
fi

echo "Deploying $tag to $env_name (previous: ${previous:-none})"
# Pull before recording the tag: if the image is missing (or built for the wrong
# architecture), tags.env keeps pointing at the running version. A variable in the
# environment overrides the one in tags.env.
env "$var=$tag" docker compose --env-file tags.env pull "$service"
set_tag "$tag"
docker compose --env-file tags.env up -d "$service"

if healthy; then
  echo "$env_name is healthy on $tag"
  docker image prune -f >/dev/null
else
  echo "Health check failed on $tag" >&2
  if [[ -n "$previous" ]]; then
    echo "Rolling back to $previous" >&2
    set_tag "$previous"
    docker compose --env-file tags.env up -d "$service"
  fi
  exit 1
fi
