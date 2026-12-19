#!/usr/bin/env bash
set -euo pipefail

source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

usage() {
  cat <<EOF
usage: $(basename "$0") [--release] [--fresh-db] [--refresh-build-data] [--] [serve args...]

Runs the Rust server on the host on port 2285 against the e2e compose Postgres (127.0.0.1:5435),
so e2e specs that do not docker exec into immich-e2e-server can run against it:
  cd e2e && TMPDIR=/tmp VITEST_DISABLE_DOCKER_SETUP=true pnpm exec vitest --run src/specs/server/api/server.e2e-spec.ts

  --release              build with --release
  --fresh-db             recreate the e2e Postgres container with an empty volume and wipe server-rs/.data
  --refresh-build-data   re-copy /build (www, plugins, geodata, build-lock.json) from the image into server-rs/.build

Stops the immich-e2e-server container if it is running (it holds port 2285).
Media goes to server-rs/.data, build data to server-rs/.build.
EOF
}

profile=()
fresh_db=false
refresh_build=false
serve_args=()

while [ "$#" -gt 0 ]; do
  case "$1" in
    -h | --help) usage; exit 0 ;;
    --release) profile=(--release) ;;
    --fresh-db) fresh_db=true ;;
    --refresh-build-data) refresh_build=true ;;
    --) shift; serve_args+=("$@"); break ;;
    *) serve_args+=("$1") ;;
  esac
  shift
done

media_dir="$SERVER_RS_DIR/.data"
build_dir="$SERVER_RS_DIR/.build"

if [ -n "$(docker ps -q -f name="^${SERVER_CONTAINER}$")" ]; then
  log "stopping $SERVER_CONTAINER to free port 2285"
  docker stop "$SERVER_CONTAINER" >/dev/null
fi

if [ "$fresh_db" = "true" ]; then
  log "recreating e2e database"
  compose node up -d --force-recreate --renew-anon-volumes --no-deps database
  rm -rf "$media_dir"
fi
compose node up -d --no-deps database redis e2e-auth-server

log "waiting for Postgres on 127.0.0.1:5435"
until docker exec immich-e2e-postgres pg_isready -U postgres -d immich >/dev/null 2>&1; do
  sleep 1
done

if [ "$refresh_build" = "true" ] || [ ! -d "$build_dir/www" ]; then
  source_image="$RUST_IMAGE"
  if ! docker image inspect "$source_image" >/dev/null 2>&1; then
    source_image="$NODE_IMAGE"
  fi
  log "copying /build from $source_image into $build_dir"
  rm -rf "$build_dir"
  mkdir -p "$build_dir"
  container="$(docker create "$source_image")"
  docker cp "$container:/build/." "$build_dir/" >/dev/null
  docker rm "$container" >/dev/null
fi

mkdir -p "$media_dir"

cd "$SERVER_RS_DIR"
export DB_URL="postgres://postgres:postgres@127.0.0.1:5435/immich"
export IMMICH_MEDIA_LOCATION="$media_dir"
export IMMICH_BUILD_DATA="$build_dir"
export IMMICH_HELMET_FILE="${IMMICH_HELMET_FILE:-$REPO_ROOT/server/helmet.json}"
export IMMICH_PORT=2285
export IMMICH_ENV=testing
export IMMICH_CONFIG_MACHINE_LEARNING_ENABLED=false
export IMMICH_TELEMETRY_INCLUDE=all
export IMMICH_IGNORE_MOUNT_CHECK_ERRORS=true
export IMMICH_ML_EMBEDDED=false
export IMMICH_BUILD=1234567890
export IMMICH_BUILD_URL=https://github.com/immich-app/immich/actions/runs/1234567890
export IMMICH_BUILD_IMAGE=e2e
export IMMICH_BUILD_IMAGE_URL=https://github.com/immich-app/immich/pkgs/container/immich-server
export IMMICH_REPOSITORY=immich-app/immich
export IMMICH_REPOSITORY_URL=https://github.com/immich-app/immich
export IMMICH_SOURCE_REF=e2e
export IMMICH_SOURCE_COMMIT=e2eeeeeeeeeeeeeeeeee
export IMMICH_SOURCE_URL=https://github.com/immich-app/immich/commit/e2eeeeeeeeeeeeeeeeee

log "starting immich serve on http://127.0.0.1:2285"
exec cargo run ${profile[@]+"${profile[@]}"} -p immich-cli -- serve ${serve_args[@]+"${serve_args[@]}"}
