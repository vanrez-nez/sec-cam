#!/usr/bin/env bash
set -euo pipefail

# Stop local sec-cam recorder and API processes started via scripts/start.sh.

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
RUN_DIR="$ROOT_DIR/run"

stop_proc() {
  local name="$1"
  local pid_file="$RUN_DIR/$name.pid"

  if [ ! -f "$pid_file" ]; then
    echo "$name not running (no pid file)"
    return 0
  fi

  local pid
  pid="$(cat "$pid_file")"

  if kill -0 "$pid" 2>/dev/null; then
    kill "$pid"
    echo "Stopped $name (pid $pid)"
  else
    echo "$name not running (stale pid $pid)"
  fi

  rm -f "$pid_file"
}

stop_proc "sec-cam-recorder"
stop_proc "sec-cam-api"
