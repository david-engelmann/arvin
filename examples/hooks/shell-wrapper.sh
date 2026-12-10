#!/bin/sh
# Minimal supervisor shell wrapper gating a child command behind an arvin state evaluation.
set -eu

if [ "$#" -lt 3 ]; then
  echo "usage: $0 <state.json> <run-id> <command> [args...]" >&2
  exit 2
fi

STATE_FILE="$1"
RUN_ID="$2"
shift 2

STAGE_OUT="$(arvin --state "$STATE_FILE" stage "$RUN_ID")"
CURRENT_STAGE="$(printf '%s\n' "$STAGE_OUT" | awk '/^stage / { $1=""; sub(/^ /, ""); print; exit }')"

if [ "$CURRENT_STAGE" = "kill" ]; then
  echo "refusing launch: run $RUN_ID is at stage kill" >&2
  exit 1
fi

exec "$@"
