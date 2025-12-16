#!/bin/bash
# Cross-compile sec-cam for Raspberry Pi (ARM64)

set -e

echo "🔨 Cross-compiling sec-cam for Raspberry Pi (ARM64)..."

# Check if docker is running
if ! docker info > /dev/null 2>&1; then
    echo "❌ Docker is not running. Please start Docker first."
    exit 1
fi

# Build using cross-compilation Dockerfile
echo "📦 Building ARM64 binary..."
docker buildx build \
    --platform linux/arm64 \
    -f Dockerfile.cross \
    -t sec-cam:arm64 \
    --load \
    .

# Create output directory
mkdir -p dist/arm64

# Extract binary from image
echo "📤 Extracting binary..."
CONTAINER_ID=$(docker create sec-cam:arm64)
docker cp $CONTAINER_ID:/app/sec-cam dist/arm64/sec-cam
docker cp $CONTAINER_ID:/app/config.example.json dist/arm64/
docker rm $CONTAINER_ID

# Make executable
chmod +x dist/arm64/sec-cam

echo ""
echo "✅ Build complete!"
echo ""
echo "📦 ARM64 binary: dist/arm64/sec-cam"
echo "📋 Example config: dist/arm64/config.example.json"
echo ""
echo "To deploy to Raspberry Pi:"
echo "  ./scripts/deploy-pi.sh pi@192.168.1.100"
