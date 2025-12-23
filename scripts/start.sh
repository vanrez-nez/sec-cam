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

  if [ -f "$pid_file" ] && kill -0 "$(cat "$pid_file")" 2>/dev/null; then
    local pid
    pid="$(cat "$pid_file")"
    read -r -p "$name already running (pid $pid). Restart it? [y/N] " resp
    case "${resp:-N}" in
      y|Y|yes|YES)
        echo "Stopping existing $name (pid $pid)..."
        kill "$pid" 2>/dev/null || true
        for _ in {1..20}; do
          if ! kill -0 "$pid" 2>/dev/null; then
            break
          fi
          sleep 0.2
        done
        if kill -0 "$pid" 2>/dev/null; then
          echo "Could not stop $name (pid $pid); aborting start."
          return 1
        fi
        rm -f "$pid_file"
        ;;
      *)
        echo "Skipping $name; already running."
        return 0
        ;;
    esac
  else
    rm -f "$pid_file" 2>/dev/null || true
  fi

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
