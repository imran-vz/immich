#!/usr/bin/env bash
set -euo pipefail

source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

usage() {
  cat <<EOF
usage: $(basename "$0") [--node] [--no-build] [--no-web] [--rerun] [--keep-up] [--output FILE]

Runs the full e2e suite (vitest default config, vitest maintenance config, Playwright web and maintenance projects)
on a fresh stack and records per-test status as {suite: {file: {test: status}}}.

  default      Rust image; writes parity/e2e-rust-latest.json and diffs it against parity/e2e-baseline.json
  --node       Node image; reruns failed files once (flaky detection) and writes parity/e2e-baseline.json
  --no-build   do not rebuild the Rust image first
  --no-web     skip the Playwright web project
  --rerun      rerun failed files once and mark tests that pass on rerun as "flaky" (default for --node)
  --keep-up    leave the stack running afterwards (default: tear it down)
  --output F   write the combined result to F instead

Raw reporter output is kept in server-rs/.logs/parity/<mode>/.
EOF
}

mode=rust
build=true
web=true
rerun=false
keep_up=false
output=""

while [ "$#" -gt 0 ]; do
  case "$1" in
    -h | --help) usage; exit 0 ;;
    --node) mode=node; rerun=true ;;
    --rust) mode=rust ;;
    --no-build) build=false ;;
    --no-web) web=false ;;
    --rerun) rerun=true ;;
    --keep-up) keep_up=true ;;
    --output) output="$2"; shift ;;
    *) usage >&2; exit 1 ;;
  esac
  shift
done

baseline="$SERVER_RS_DIR/parity/e2e-baseline.json"
if [ -z "$output" ]; then
  if [ "$mode" = "node" ]; then output="$baseline"; else output="$SERVER_RS_DIR/parity/e2e-rust-latest.json"; fi
fi

work="$SERVER_RS_DIR/.logs/parity/$mode"
rm -rf "$work"
mkdir -p "$work" "$(dirname "$output")"
parity() { node "$SCRIPTS_DIR/parity.mjs" "$@"; }

if [ "$mode" = "rust" ] && [ "$build" = "true" ]; then
  build_rust_image
fi

cleanup() {
  if [ "$keep_up" = "false" ]; then
    stack_down
  fi
}
trap cleanup EXIT

stack_up "$mode" true
wait_for_ping

vitest_suite() {
  local suite="$1" run="$2"
  shift 2
  log "vitest $suite ($run)"
  run_vitest --reporter=default --reporter=json --outputFile.json="$work/$suite-$run.raw.json" "$@" \
    >"$work/$suite-$run.log" 2>&1 || true
  tail -n 6 "$work/$suite-$run.log" >&2
  parity normalize vitest "$work/$suite-$run.raw.json" "$work/$suite-$run.json"
}

playwright_suite() {
  local suite="$1" run="$2"
  shift 2
  local project="web"
  if [ "$suite" = "maintenance-web" ]; then project="maintenance"; fi
  log "playwright $suite ($run)"
  PLAYWRIGHT_JSON_OUTPUT_NAME="$work/$suite-$run.raw.json" run_playwright --project="$project" --reporter=line,json "$@" \
    >"$work/$suite-$run.log" 2>&1 || true
  tail -n 6 "$work/$suite-$run.log" >&2
  parity normalize playwright "$work/$suite-$run.raw.json" "$work/$suite-$run.json"
}

finish_suite() {
  local suite="$1" kind="$2"
  shift 2
  local files=()
  if [ "$rerun" = "true" ]; then
    while IFS= read -r file; do files+=("$file"); done < <(parity failed-files "$work/$suite-1.json")
  fi
  if [ "${#files[@]}" -gt 0 ]; then
    log "rerunning ${#files[@]} failed file(s) for $suite"
    "$kind" "$suite" 2 "$@" "${files[@]}"
    parity merge-rerun "$work/$suite-1.json" "$work/$suite-2.json" "$work/$suite.json"
  else
    cp "$work/$suite-1.json" "$work/$suite.json"
  fi
}

vitest_suite api 1
finish_suite api vitest_suite
maintenance_args=(--config vitest.maintenance.config.ts --exclude "**/futo-backups.e2e-spec.ts")
vitest_suite maintenance 1 "${maintenance_args[@]}"
finish_suite maintenance vitest_suite "${maintenance_args[@]}"

suites=("api=$work/api.json" "maintenance=$work/maintenance.json")
if [ "$web" = "true" ]; then
  wait_for_ping 60
  playwright_suite web 1
  finish_suite web playwright_suite
  suites+=("web=$work/web.json")
  wait_for_ping 60
  playwright_suite maintenance-web 1 --grep-invert "FUTO Backups"
  finish_suite maintenance-web playwright_suite --grep-invert "FUTO Backups"
  suites+=("maintenance-web=$work/maintenance-web.json")
fi

parity combine "$output" "${suites[@]}"
log "wrote $output"

if [ "$mode" = "rust" ] && [ -f "$baseline" ]; then
  parity diff "$baseline" "$output" | tee "$work/diff.txt"
else
  parity summary "$output"
fi
