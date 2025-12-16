#!/bin/bash
# Deploy sec-cam to Raspberry Pi

set -e

if [ -z "$1" ]; then
    echo "Usage: $0 <pi-user@pi-host>"
    echo "Example: $0 pi@192.168.1.100"
    exit 1
fi

PI_HOST=$1
DEPLOY_DIR="/home/pi/sec-cam"

echo "🚀 Deploying sec-cam to $PI_HOST..."

# Check if binary exists
if [ ! -f "dist/arm64/sec-cam" ]; then
    echo "❌ ARM64 binary not found. Run ./scripts/build-arm.sh first."
    exit 1
fi

# Create remote directory
echo "📁 Creating remote directory..."
ssh $PI_HOST "mkdir -p $DEPLOY_DIR/logs $DEPLOY_DIR/recordings"

# Copy binary
echo "📤 Uploading binary..."
scp dist/arm64/sec-cam $PI_HOST:$DEPLOY_DIR/

# Copy config if it doesn't exist
echo "📋 Uploading config..."
ssh $PI_HOST "[ -f $DEPLOY_DIR/config.json ] || cat > $DEPLOY_DIR/config.json" < dist/arm64/config.example.json

# Copy systemd service
echo "⚙️  Installing systemd service..."
cat > /tmp/sec-cam.service << 'EOF'
[Unit]
Description=sec-cam Multi-Camera RTSP Recording Service
After=network.target

[Service]
Type=simple
User=pi
WorkingDirectory=/home/pi/sec-cam
ExecStart=/home/pi/sec-cam/sec-cam /home/pi/sec-cam/config.json
Restart=always
RestartSec=10
StandardOutput=journal
StandardError=journal

[Install]
WantedBy=multi-user.target
EOF

scp /tmp/sec-cam.service $PI_HOST:/tmp/
ssh $PI_HOST "sudo mv /tmp/sec-cam.service /etc/systemd/system/ && \
    sudo systemctl daemon-reload && \
    sudo systemctl enable sec-cam"

rm /tmp/sec-cam.service

echo ""
echo "✅ Deployment complete!"
echo ""
echo "Next steps on Raspberry Pi:"
echo "  1. Edit config: ssh $PI_HOST 'nano $DEPLOY_DIR/config.json'"
echo "  2. Start service: ssh $PI_HOST 'sudo systemctl start sec-cam'"
echo "  3. Check status: ssh $PI_HOST 'sudo systemctl status sec-cam'"
echo "  4. View logs: ssh $PI_HOST 'sudo journalctl -u sec-cam -f'"
