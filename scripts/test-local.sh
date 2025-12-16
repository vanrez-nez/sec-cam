#!/bin/bash
# Test sec-cam locally using Docker with simulated RTSP stream

set -e

echo "🧪 Testing sec-cam with Docker..."

# Create necessary directories
mkdir -p recordings logs

echo "📦 Building Docker image..."
docker-compose build sec-cam

echo "🚀 Starting test environment..."
docker-compose up -d

echo ""
echo "✅ Test environment started!"
echo ""
echo "📺 MediaMTX Web UI: http://localhost:8888"
echo "📁 Recordings: ./recordings/"
echo "📋 Logs: ./logs/"
echo ""
echo "To view logs:"
echo "  docker-compose logs -f sec-cam"
echo ""
echo "To stop:"
echo "  docker-compose down"
echo ""
echo "Waiting for recordings to start (check ./recordings/)..."
