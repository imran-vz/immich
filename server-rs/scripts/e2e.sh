#!/usr/bin/env bash
set -euo pipefail

source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

usage() {
  cat <<EOF
usage: $(basename "$0") [--node|--rust] [--no-build] [--fresh] [--down] [--web] [--] [test args...]

  --node       run against the Node reference image ($NODE_IMAGE)
  --rust       run against the Rust image ($RUST_IMAGE, default)
  --no-build   do not rebuild the Rust image first
  --fresh      recreate all containers with new anonymous volumes (empty database and /data)
  --down       tear the stack down after the run
  --web        run Playwright (default --project=web) instead of vitest
  --up-only    bring the stack up and wait for the server, run no tests

Remaining args go to vitest (or playwright with --web), run from e2e/, e.g.
  $(basename "$0") --rust src/specs/server/api/server.e2e-spec.ts
  $(basename "$0") --node -- --config vitest.maintenance.config.ts
  $(basename "$0") --rust --web src/specs/web/auth.e2e-spec.ts
EOF
}

mode=rust
build=true
fresh=false
down=false
web=false
up_only=false
args=()

while [ "$#" -gt 0 ]; do
  case "$1" in
    -h | --help) usage; exit 0 ;;
    --node) mode=node ;;
    --rust) mode=rust ;;
    --no-build) build=false ;;
    --fresh) fresh=true ;;
    --down) down=true ;;
    --web) web=true ;;
    --up-only) up_only=true ;;
    --) shift; args+=("$@"); break ;;
    *) args+=("$1") ;;
  esac
  shift
done

if [ "$mode" = "rust" ] && [ "$build" = "true" ]; then
  build_rust_image
fi

stack_up "$mode" "$fresh"
wait_for_ping

status=0
if [ "$up_only" = "false" ]; then
  if [ "$web" = "true" ]; then
    has_project=false
    for arg in ${args[@]+"${args[@]}"}; do
      case "$arg" in --project*) has_project=true ;; esac
    done
    if [ "$has_project" = "false" ]; then
      args=(--project=web ${args[@]+"${args[@]}"})
    fi
    run_playwright ${args[@]+"${args[@]}"} || status=$?
  else
    run_vitest ${args[@]+"${args[@]}"} || status=$?
  fi
fi

if [ "$down" = "true" ]; then
  stack_down
fi

exit "$status"
