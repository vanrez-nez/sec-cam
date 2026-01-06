#!/usr/bin/env bash
set -euo pipefail

# Simple local launcher for sec-cam recorder and API (no systemd required).
# Uses PID files in ./run and logs stdout/err to ./logs/<name>.out.

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

# Load .env file if it exists
if [ -f "$ROOT_DIR/.env" ]; then
    set -a
    source "$ROOT_DIR/.env"
    set +a
fi

BINS=("sec-cam-recorder" "sec-cam-api")
BIN_DIR="$ROOT_DIR/target/release"
RUN_DIR="$ROOT_DIR/run"
LOG_DIR="$ROOT_DIR/logs"

CONFIG_PATH="${CONFIG_PATH:-$ROOT_DIR/config.json}"
DATABASE_URL="${DATABASE_URL:-sqlite:///$ROOT_DIR/sec-cam-api.db}"

for bin in "${BINS[@]}"; do
  if [ ! -x "$BIN_DIR/$bin" ]; then
    MISSING=1
  fi
done

if [ "${MISSING:-0}" -ne 0 ]; then
  echo "Missing binaries; running cargo build --release..."
  (cd "$ROOT_DIR" && cargo build --release)
fi

if [ ! -f "$CONFIG_PATH" ]; then
    echo "Config not found at $CONFIG_PATH"
    exit 1
fi

mkdir -p "$RUN_DIR" "$LOG_DIR"

start_proc() {
  local name="$1"
  local bin="$2"
  local pid_file="$RUN_DIR/$name.pid"

  # Check if process is actually running (by binary name)
  local running_pids
  running_pids=$(pgrep -f "$bin" 2>/dev/null || true)

  if [ -n "$running_pids" ]; then
    echo "$name already running (pids: $running_pids)"
    read -r -p "Stop and restart? [y/N] " resp
    case "${resp:-N}" in
      y|Y|yes|YES)
        echo "Stopping existing $name processes..."
        for pid in $running_pids; do
          kill "$pid" 2>/dev/null || true
        done

        # Wait for processes to stop
        for _ in {1..20}; do
          if ! pgrep -f "$bin" >/dev/null 2>&1; then
            break
          fi
          sleep 0.2
        done

        # Force kill if still running
        if pgrep -f "$bin" >/dev/null 2>&1; then
          pkill -9 -f "$bin" 2>/dev/null || true
          sleep 0.5
        fi

        if pgrep -f "$bin" >/dev/null 2>&1; then
          echo "Could not stop $name; aborting start."
          return 1
        fi
        ;;
      *)
        echo "Skipping $name; already running."
        return 0
        ;;
    esac
  fi

  # Clean up any stale PID file
  rm -f "$pid_file" 2>/dev/null || true

  # Start the process
  (
    CONFIG_PATH="$CONFIG_PATH"
    DATABASE_URL="$DATABASE_URL"
    API_PORT="${API_PORT:-}"
    API_HOST="${API_HOST:-}"
    JWT_SECRET="${JWT_SECRET:-}"
    nohup "$bin" > "$LOG_DIR/$name.out" 2>&1 &
    echo $! > "$pid_file"
  )

  echo "Started $name (pid $(cat "$pid_file"))"
}

for bin in "${BINS[@]}"; do
  start_proc "$bin" "$BIN_DIR/$bin"
done
