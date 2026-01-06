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

# Check if binaries exist
if [ ! -f "dist/arm64/sec-cam-recorder" ] || [ ! -f "dist/arm64/sec-cam-api" ]; then
    echo "❌ ARM64 binaries not found. Run ./scripts/build-arm.sh first."
    exit 1
fi

# Create remote directory
echo "📁 Creating remote directory..."
ssh $PI_HOST "mkdir -p $DEPLOY_DIR/logs $DEPLOY_DIR/recordings $DEPLOY_DIR/data"

# Copy binaries
echo "📤 Uploading binaries..."
scp dist/arm64/sec-cam-recorder $PI_HOST:$DEPLOY_DIR/
scp dist/arm64/sec-cam-api $PI_HOST:$DEPLOY_DIR/

# Copy config if it doesn't exist
echo "📋 Uploading config..."
ssh $PI_HOST "[ -f $DEPLOY_DIR/config.json ] || cat > $DEPLOY_DIR/config.json" < dist/arm64/config.example.json

# Copy systemd services
echo "⚙️  Installing systemd services..."

# Recorder service
cat > /tmp/sec-cam-recorder.service << 'EOF'
[Unit]
Description=sec-cam Multi-Camera RTSP Recording Service
After=network.target

[Service]
Type=simple
User=pi
WorkingDirectory=/home/pi/sec-cam
ExecStart=/home/pi/sec-cam/sec-cam-recorder /home/pi/sec-cam/config.json
Restart=always
RestartSec=10
StandardOutput=journal
StandardError=journal

[Install]
WantedBy=multi-user.target
EOF

# API service
cat > /tmp/sec-cam-api.service << 'EOF'
[Unit]
Description=sec-cam API Server
After=network.target sec-cam-recorder.service

[Service]
Type=simple
User=pi
WorkingDirectory=/home/pi/sec-cam
Environment="DATABASE_URL=sqlite:///home/pi/sec-cam/data/sec-cam-api.db"
Environment="CONFIG_PATH=/home/pi/sec-cam/config.json"
Environment="API_HOST=0.0.0.0"
Environment="API_PORT=8080"
Environment="JWT_SECRET=CHANGE_THIS_IN_PRODUCTION"
ExecStart=/home/pi/sec-cam/sec-cam-api
Restart=always
RestartSec=10
StandardOutput=journal
StandardError=journal

[Install]
WantedBy=multi-user.target
EOF

scp /tmp/sec-cam-recorder.service $PI_HOST:/tmp/
scp /tmp/sec-cam-api.service $PI_HOST:/tmp/
ssh $PI_HOST "sudo mv /tmp/sec-cam-recorder.service /etc/systemd/system/ && \
    sudo mv /tmp/sec-cam-api.service /etc/systemd/system/ && \
    sudo systemctl daemon-reload && \
    sudo systemctl enable sec-cam-recorder && \
    sudo systemctl enable sec-cam-api"

rm /tmp/sec-cam-recorder.service /tmp/sec-cam-api.service

echo ""
echo "✅ Deployment complete!"
echo ""
echo "Next steps on Raspberry Pi:"
echo "  1. Edit config: ssh $PI_HOST 'nano $DEPLOY_DIR/config.json'"
echo "  2. Generate JWT secret: ssh $PI_HOST 'openssl rand -hex 32'"
echo "  3. Update JWT_SECRET in /etc/systemd/system/sec-cam-api.service"
echo "  4. Start services:"
echo "     ssh $PI_HOST 'sudo systemctl start sec-cam-recorder'"
echo "     ssh $PI_HOST 'sudo systemctl start sec-cam-api'"
echo "  5. Check status:"
echo "     ssh $PI_HOST 'sudo systemctl status sec-cam-recorder'"
echo "     ssh $PI_HOST 'sudo systemctl status sec-cam-api'"
echo "  6. View logs:"
echo "     ssh $PI_HOST 'sudo journalctl -u sec-cam-recorder -f'"
echo "     ssh $PI_HOST 'sudo journalctl -u sec-cam-api -f'"
