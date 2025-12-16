# Docker & Cross-Compilation Guide

This guide covers testing with Docker and cross-compiling for Raspberry Pi.

## Quick Start: Testing with Docker

Test the application locally with a simulated RTSP camera:

```bash
# Start test environment (MediaMTX + simulated camera + sec-cam)
./scripts/test-local.sh

# View logs
docker-compose logs -f sec-cam

# Check recordings
ls -la recordings/

# Stop
docker-compose down
```

This will:
- Start MediaMTX RTSP server
- Start a simulated camera (test pattern)
- Start sec-cam recording the simulated stream
- Create 30-second video segments in `./recordings/`

## Cross-Compilation for Raspberry Pi

### Prerequisites

- Docker with buildx support
- SSH access to your Raspberry Pi

### Step 1: Build ARM64 Binary

```bash
./scripts/build-arm.sh
```

This creates: `dist/arm64/sec-cam` (ARM64 binary)

### Step 2: Deploy to Raspberry Pi

```bash
# Deploy and install as systemd service
./scripts/deploy-pi.sh pi@192.168.1.100

# SSH into Pi and edit config
ssh pi@192.168.1.100
cd sec-cam
nano config.json
# Update with your camera IP, username, password

# Start the service
sudo systemctl start sec-cam

# Check status
sudo systemctl status sec-cam

# View logs
sudo journalctl -u sec-cam -f
```

## Manual Cross-Compilation (Alternative)

If you prefer using `cross`:

```bash
# Install cross
cargo install cross

# Build for Raspberry Pi 3/4 (64-bit)
cross build --release --target aarch64-unknown-linux-gnu

# Build for Raspberry Pi 2/3/4 (32-bit)
cross build --release --target armv7-unknown-linux-gnueabihf

# Binary location
# 64-bit: target/aarch64-unknown-linux-gnu/release/sec-cam
# 32-bit: target/armv7-unknown-linux-gnueabihf/release/sec-cam
```

## Docker Compose Services

### MediaMTX (RTSP Server)
- Port 8554: RTSP
- Port 8888: Web UI
- URL: `rtsp://localhost:8554/test_camera`

### Camera Simulator
- Generates 1920x1080 test pattern
- Publishes to MediaMTX

### sec-cam
- Records from MediaMTX
- Outputs to `./recordings/`
- Logs to `./logs/`

## Testing Your Real Camera

1. Start only MediaMTX:
```bash
docker-compose up -d mediamtx
```

2. Point your real camera's RTSP stream to record:
```bash
# Edit config.test.json
nano config.test.json
# Change rtsp_url to your camera's URL

# Start sec-cam
docker-compose up sec-cam
```

## Dockerfile Variants

### Dockerfile
- For local testing (same architecture)
- Faster builds
- Use with: `docker-compose build`

### Dockerfile.cross
- For cross-compiling to ARM64
- Multi-stage build with cross-compilation tools
- Use with: `./scripts/build-arm.sh`

## Troubleshooting

### Docker Build Fails

```bash
# Clean and rebuild
docker-compose down
docker-compose build --no-cache
```

### Cross-Compilation Fails

```bash
# Enable Docker buildx
docker buildx create --use

# Try again
./scripts/build-arm.sh
```

### Binary Won't Run on Pi

Check architecture:
```bash
# On Raspberry Pi
uname -m

# If output is "aarch64" - use ARM64 binary
# If output is "armv7l" - need 32-bit binary

# Rebuild for correct architecture
cross build --release --target armv7-unknown-linux-gnueabihf
```

### Permission Denied

```bash
# On Raspberry Pi
chmod +x ~/sec-cam/sec-cam

# For recordings directory
sudo chown -R pi:pi ~/sec-cam/recordings
```

## Development Workflow

1. **Make changes** to code
2. **Test locally** with Docker: `./scripts/test-local.sh`
3. **Build for Pi**: `./scripts/build-arm.sh`
4. **Deploy**: `./scripts/deploy-pi.sh pi@192.168.1.100`
5. **Check logs**: `ssh pi@192.168.1.100 'sudo journalctl -u sec-cam -f'`

## Performance Tips

### Reduce Build Time

Cache Rust dependencies:
```bash
# First build will be slow
./scripts/build-arm.sh

# Subsequent builds are faster (cached dependencies)
```

### Speed Up Cross-Compilation

Use `sccache` for distributed compilation caching:
```bash
cargo install sccache
export RUSTC_WRAPPER=sccache
./scripts/build-arm.sh
```

## CI/CD Integration

Example GitHub Actions workflow:

```yaml
name: Build ARM64

on: [push]

jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - name: Set up Docker Buildx
        uses: docker/setup-buildx-action@v2
      - name: Build ARM64 binary
        run: ./scripts/build-arm.sh
      - name: Upload artifact
        uses: actions/upload-artifact@v3
        with:
          name: sec-cam-arm64
          path: dist/arm64/sec-cam
```

## Next Steps

- See [README.md](README.md) for general documentation
- See [DOCKER.md](DOCKER.md) (this file) for Docker specifics
- See [config.example.json](config.example.json) for configuration options
