#!/usr/bin/env bash
set -euo pipefail

# Show status of local sec-cam recorder and API processes.

check_proc() {
  local name="$1"
  local binary="$2"

  local pids
  pids=$(pgrep -f "$binary" 2>/dev/null || true)

  if [ -z "$pids" ]; then
    echo "❌ $name: not running"
  else
    echo "✅ $name: running (pids: $pids)"
    for pid in $pids; do
      ps -p "$pid" -o pid,etime,rss,command | tail -n 1
    done
  fi
}

echo "Local sec-cam process status:"
echo "=============================="
echo ""

check_proc "sec-cam-recorder" "target/release/sec-cam-recorder"
echo ""
check_proc "sec-cam-api" "target/release/sec-cam-api"
echo ""

# Show Docker status if docker-compose is available
if command -v docker-compose &> /dev/null; then
  echo "Docker services:"
  echo "================"
  docker-compose ps 2>/dev/null || echo "No docker-compose services running"
fi
