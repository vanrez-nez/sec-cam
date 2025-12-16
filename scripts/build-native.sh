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

# Build release binary
echo "📦 Building release binary..."
cargo build --release

# Create dist directory
mkdir -p dist/native

# Copy binary
cp target/release/sec-cam dist/native/
cp config.example.json dist/native/

echo ""
echo "✅ Build complete!"
echo ""
echo "📦 Binary: dist/native/sec-cam"
echo "📋 Example config: dist/native/config.example.json"
echo ""
echo "To run:"
echo "  cd dist/native"
echo "  cp config.example.json config.json"
echo "  # Edit config.json with your camera details"
echo "  ./sec-cam config.json"
