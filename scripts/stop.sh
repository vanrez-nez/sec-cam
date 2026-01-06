#!/usr/bin/env bash
set -euo pipefail

# Stop local sec-cam recorder and API processes.
# Finds and stops processes by name, not by PID files.

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
RUN_DIR="$ROOT_DIR/run"

stop_proc() {
  local name="$1"
  local binary="$2"

  # Find all PIDs for this binary
  local pids
  pids=$(pgrep -f "$binary" 2>/dev/null || true)

  if [ -z "$pids" ]; then
    echo "$name not running"
    rm -f "$RUN_DIR/$name.pid" 2>/dev/null
    return 0
  fi

  # Stop each process
  local count=0
  for pid in $pids; do
    if kill "$pid" 2>/dev/null; then
      echo "Stopped $name (pid $pid)"
      count=$((count + 1))
    fi
  done

  # Wait for processes to stop (up to 5 seconds)
  for i in {1..10}; do
    if ! pgrep -f "$binary" >/dev/null 2>&1; then
      break
    fi
    sleep 0.5
  done

  # Force kill if still running
  pids=$(pgrep -f "$binary" 2>/dev/null || true)
  if [ -n "$pids" ]; then
    for pid in $pids; do
      if kill -9 "$pid" 2>/dev/null; then
        echo "Force stopped $name (pid $pid)"
      fi
    done
  fi

  # Clean up PID file
  rm -f "$RUN_DIR/$name.pid" 2>/dev/null

  if [ $count -gt 0 ]; then
    echo "Stopped $count instance(s) of $name"
  fi
}

stop_proc "sec-cam-recorder" "target/release/sec-cam-recorder"
stop_proc "sec-cam-api" "target/release/sec-cam-api"
