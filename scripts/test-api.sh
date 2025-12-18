#!/bin/bash
# Test script for sec-cam-api end-to-end tests

set -e

echo "🧪 Running sec-cam-api End-to-End Tests"
echo "========================================"
echo ""

# Change to API directory
cd "$(dirname "$0")/../crates/sec-cam-api"

# Run tests with output
echo "Running integration tests..."
cargo test --test api_e2e -- --test-threads=1 --nocapture

echo ""
echo "✅ All tests passed!"
