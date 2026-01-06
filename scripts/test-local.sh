#!/bin/bash
# Test sec-cam locally using Docker with simulated RTSP stream

set -e

echo "🧪 Testing sec-cam with Docker..."

# Create necessary directories
mkdir -p recordings logs

echo "📦 Building Docker images..."
docker-compose build recorder api

echo "🚀 Starting test environment..."
docker-compose up -d

echo ""
echo "✅ Test environment started!"
echo ""
echo "📺 MediaMTX Web UI: http://localhost:8888"
echo "🌐 Web Manager: http://localhost:3000"
echo "🔌 API Server: http://localhost:4040/api/v1"
echo "📁 Recordings: ./recordings/"
echo "📋 Logs: ./logs/"
echo ""
echo "To view logs:"
echo "  docker-compose logs -f recorder"
echo "  docker-compose logs -f api"
echo ""
echo "To stop:"
echo "  docker-compose down"
echo ""
echo "Waiting for recordings to start (check ./recordings/)..."
