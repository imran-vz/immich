#!/usr/bin/env bash

SCRIPTS_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SERVER_RS_DIR="$(cd "$SCRIPTS_DIR/.." && pwd)"
REPO_ROOT="$(cd "$SERVER_RS_DIR/.." && pwd)"
E2E_DIR="$REPO_ROOT/e2e"
COMPOSE_FILE="$E2E_DIR/docker-compose.yml"
RUST_OVERRIDE="$SERVER_RS_DIR/docker/e2e.override.yml"
NODE_IMAGE="immich-server:latest"
RUST_IMAGE="immich-server-rs:latest"
SERVER_CONTAINER="immich-e2e-server"
PING_URL="http://127.0.0.1:2285/api/server/ping"
PNPM="${PNPM:-$(command -v pnpm || echo "$HOME/.vite-plus/bin/pnpm")}"
E2E_BUILD_ARGS=(
  --build-arg BUILD_ID=1234567890
  --build-arg BUILD_IMAGE=e2e
  --build-arg BUILD_SOURCE_REF=e2e
  --build-arg BUILD_SOURCE_COMMIT=e2eeeeeeeeeeeeeeeeee
)

log() {
  echo "[$(date +%H:%M:%S)] $*" >&2
}

compose() {
  local mode="$1"
  shift
  if [ "$mode" = "rust" ]; then
    docker compose -f "$COMPOSE_FILE" -f "$RUST_OVERRIDE" "$@"
  else
    docker compose -f "$COMPOSE_FILE" "$@"
  fi
}

build_rust_image() {
  log "building $RUST_IMAGE"
  DOCKER_BUILDKIT=1 docker build -f "$SERVER_RS_DIR/Dockerfile" -t "$RUST_IMAGE" "${E2E_BUILD_ARGS[@]}" "$REPO_ROOT"
}

image_for_mode() {
  if [ "$1" = "rust" ]; then echo "$RUST_IMAGE"; else echo "$NODE_IMAGE"; fi
}

running_server_image() {
  docker inspect -f '{{.Config.Image}}' "$SERVER_CONTAINER" 2>/dev/null || true
}

stack_up() {
  local mode="$1" fresh="${2:-false}"
  local wanted current
  wanted="$(image_for_mode "$mode")"
  current="$(running_server_image)"
  if [ "$fresh" = "true" ] || { [ -n "$current" ] && [ "$current" != "$wanted" ]; }; then
    log "starting fresh e2e stack ($mode)"
    compose "$mode" up -d --force-recreate --renew-anon-volumes --remove-orphans
  else
    log "starting e2e stack ($mode)"
    compose "$mode" up -d --remove-orphans
  fi
}

stack_down() {
  log "stopping e2e stack"
  docker compose -f "$COMPOSE_FILE" down --volumes --remove-orphans
}

wait_for_ping() {
  local timeout="${1:-180}" waited=0
  log "waiting for $PING_URL"
  until curl -fsS -m 2 "$PING_URL" >/dev/null 2>&1; do
    local state
    state="$(docker inspect -f '{{.State.Status}} {{.State.ExitCode}}' "$SERVER_CONTAINER" 2>/dev/null || echo missing)"
    if [ "${state%% *}" != "running" ] && [ "${state%% *}" != "created" ] && [ "${state%% *}" != "restarting" ]; then
      log "$SERVER_CONTAINER is not running (status/exit: $state)"
      docker logs --tail 50 "$SERVER_CONTAINER" >&2 || true
      return 1
    fi
    if [ "$waited" -ge "$timeout" ]; then
      log "server did not answer within ${timeout}s"
      docker logs --tail 50 "$SERVER_CONTAINER" >&2 || true
      return 1
    fi
    sleep 1
    waited=$((waited + 1))
  done
  log "server is up after ${waited}s"
}

run_vitest() {
  (cd "$E2E_DIR" && TMPDIR=/tmp VITEST_DISABLE_DOCKER_SETUP=true "$PNPM" exec vitest --run "$@")
}

run_playwright() {
  (cd "$E2E_DIR" && TMPDIR=/tmp PLAYWRIGHT_DISABLE_WEBSERVER=1 "$PNPM" exec playwright test "$@")
}
