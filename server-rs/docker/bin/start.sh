#!/usr/bin/env bash

QUIET=false
if [ "${1:-}" = "immich-admin" ]; then
  QUIET=true
fi

log_message() {
  if [ "$QUIET" = "false" ]; then
    echo "$@"
  fi
}

log_message "Initializing Immich $IMMICH_SOURCE_REF"

lib_path="/usr/lib/$(arch)-linux-gnu/libmimalloc.so.3"
if [ -f "$lib_path" ]; then
  export LD_PRELOAD="$lib_path"
  export MIMALLOC_PURGE_DELAY="${MIMALLOC_PURGE_DELAY:-0}"
  export MIMALLOC_ALLOW_THP="${MIMALLOC_ALLOW_THP:-0}"
else
  log_message "skipping libmimalloc - path not found $lib_path"
fi

read_file_and_export() {
	fname="${!1}"
	if [[ -z $fname ]] && [[ -e "$CREDENTIALS_DIRECTORY/$2" ]]; then
		fname="${CREDENTIALS_DIRECTORY}/$2"
	fi
	if [[ -n $fname ]]; then
		content="$(< "$fname")"
		export "$2"="${content}"
		unset "$1"
	fi
}
read_file_and_export "DB_URL_FILE" "DB_URL"
read_file_and_export "DB_HOSTNAME_FILE" "DB_HOSTNAME"
read_file_and_export "DB_DATABASE_NAME_FILE" "DB_DATABASE_NAME"
read_file_and_export "DB_USERNAME_FILE" "DB_USERNAME"
read_file_and_export "DB_PASSWORD_FILE" "DB_PASSWORD"
read_file_and_export "REDIS_PASSWORD_FILE" "REDIS_PASSWORD"

if [ "$#" -gt 0 ]; then
  exec immich "$@"
fi

exec immich serve
