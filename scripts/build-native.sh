#!/bin/bash
# Build sec-cam natively (for current architecture)

set -e

echo "🔨 Building sec-cam..."

# Check if cargo is installed
if ! command -v cargo &> /dev/null; then
    echo "❌ Rust/Cargo not found. Install from https://rustup.rs"
    exit 1
fi

# Check if ffmpeg is installed
if ! command -v ffmpeg &> /dev/null; then
    echo "⚠️  Warning: FFmpeg not found. The binary will not run without FFmpeg."
    echo "   Install: brew install ffmpeg (macOS) or apt-get install ffmpeg (Linux)"
fi

# Build release binaries
echo "📦 Building release binaries..."
cargo build --release --bin sec-cam-recorder
cargo build --release --bin sec-cam-api

# Create dist directory
mkdir -p dist/native

# Copy binaries
cp target/release/sec-cam-recorder dist/native/
cp target/release/sec-cam-api dist/native/
cp config.example.json dist/native/

echo ""
echo "✅ Build complete!"
echo ""
echo "📦 Recorder binary: dist/native/sec-cam-recorder"
echo "📦 API binary: dist/native/sec-cam-api"
echo "📋 Example config: dist/native/config.example.json"
echo ""
echo "To run:"
echo "  cd dist/native"
echo "  cp config.example.json config.json"
echo "  # Edit config.json with your camera details"
echo "  "
echo "  # Start recorder:"
echo "  ./sec-cam-recorder config.json"
echo "  "
echo "  # Start API (in another terminal):"
echo "  export JWT_SECRET=\$(openssl rand -hex 32)"
echo "  export DATABASE_URL=sqlite:///sec-cam-api.db"
echo "  ./sec-cam-api"
