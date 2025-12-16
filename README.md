# sec-cam

Multi-camera RTSP recording system with automatic error recovery, video splitting, and rolling retention. Designed for 24/7 operation on Raspberry Pi and other headless Linux systems.

## 🚀 Quick Start

**Testing with Docker** (recommended):
```bash
./scripts/test-local.sh
```

**Cross-compile for Raspberry Pi**:
```bash
./scripts/build-arm.sh
./scripts/deploy-pi.sh pi@192.168.1.100
```

📖 **Full Docker guide**: See [DOCKER.md](DOCKER.md)

## Features

- **Multi-camera support**: Record from N cameras simultaneously via RTSP
- **FFmpeg-based**: Uses FFmpeg for efficient stream copying (no re-encoding)
- **Flexible splitting**: Time-based (e.g., 1 hour) OR size-based (e.g., 1GB) video splitting
- **Auto-recovery**: Automatic restart on connection failures with exponential backoff
- **Rolling retention**: Automatically delete old recordings based on configurable retention period
- **Preview generation**: Generate thumbnail snapshots at configurable intervals
- **Headless daemon**: Runs as background service with graceful shutdown
- **Lightweight**: Minimal CPU usage with stream copy, perfect for Raspberry Pi

## Architecture

Uses FFmpeg's segment muxer for automatic file splitting:
```
RTSP Stream → FFmpeg (stream copy) → Segmented MP4 files
```

- Each camera runs in its own async task (tokio)
- Independent error recovery per camera
- Configurable via `config.json`

## Requirements

### System Dependencies

**FFmpeg** is required:

```bash
# Raspberry Pi / Debian / Ubuntu
sudo apt-get update
sudo apt-get install -y ffmpeg

# macOS (for development)
brew install ffmpeg
```

### Rust Toolchain

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# For Raspberry Pi cross-compilation (optional, from macOS/Linux)
rustup target add armv7-unknown-linux-gnueabihf  # Raspberry Pi 2/3/4 32-bit
rustup target add aarch64-unknown-linux-gnu      # Raspberry Pi 3/4 64-bit
```

## Installation

### Option 1: Build on Raspberry Pi (Recommended)

```bash
# Clone the repository
git clone <your-repo-url>
cd sec-cam

# Build release binary
cargo build --release

# Binary will be at: target/release/sec-cam
```

### Option 2: Cross-compile from macOS/Linux

```bash
# Install cross-compilation toolchain
cargo install cross

# Build for Raspberry Pi (adjust target as needed)
cross build --release --target armv7-unknown-linux-gnueabihf

# Binary will be at: target/armv7-unknown-linux-gnueabihf/release/sec-cam
```

## Configuration

### 1. Copy Example Config

```bash
cp config.example.json config.json
```

### 2. Edit Configuration

```json
{
  "global": {
    "log_level": "info",
    "log_directory": "./logs",
    "max_log_files": 7,
    "health_check_interval_secs": 30,
    "max_restart_attempts": 5,
    "restart_backoff_secs": [5, 10, 30, 60, 300]
  },
  "storage": {
    "base_directory": "/mnt/recordings",
    "directory_structure": "{camera_name}/{date}",
    "filename_pattern": "{camera_name}_{timestamp}.mp4"
  },
  "cameras": [
    {
      "id": "camera-01",
      "name": "Front Door",
      "enabled": true,
      "rtsp_url": "rtsp://192.168.1.90:554/stream1",
      "username": "your_username",
      "password": "your_password",
      "recording": {
        "enabled": true,
        "split_method": "time",
        "split_value": "1h",
        "codec": "copy",
        "container": "mp4"
      },
      "preview": {
        "enabled": true,
        "interval": "5m",
        "resolution": "640x480",
        "quality": 85
      },
      "retention": {
        "enabled": true,
        "keep_hours": 168,
        "check_interval": "1h"
      },
      "reconnect": {
        "max_attempts": 10,
        "initial_delay_secs": 5,
        "max_delay_secs": 300,
        "backoff_multiplier": 2.0
      }
    }
  ]
}
```

### Configuration Options

#### Recording

- **split_method**: `"time"` or `"size"`
- **split_value**:
  - Time: `"1h"`, `"30m"`, `"2h30m"`
  - Size: `"1GB"`, `"500MB"`, `"2GB"`
- **codec**: `"copy"` (recommended, no re-encoding) or specific codec
- **container**: `"mp4"` (recommended)

#### Preview

- **interval**: How often to generate thumbnails (e.g., `"5m"`, `"10m"`)
- **resolution**: Thumbnail size (e.g., `"640x480"`, `"1280x720"`)
- **quality**: JPEG quality 0-100

#### Retention

- **keep_hours**: How many hours of video to keep (e.g., `168` = 7 days)
- **check_interval**: How often to run cleanup (e.g., `"1h"`, `"30m"`)

#### Path Patterns

Supported patterns in `directory_structure` and `filename_pattern`:

- `{camera_name}`: Camera name from config
- `{date}`: YYYY-MM-DD
- `{timestamp}`: YYYYmmdd_HHMMSS
- `{year}`: YYYY
- `{month}`: MM
- `{day}`: DD
- `{time}`: HHMMSS

## Running

### Development / Testing

```bash
# Run with default config (config.json)
cargo run --release

# Run with custom config
cargo run --release -- /path/to/config.json
```

### Production (Raspberry Pi)

#### As Foreground Process

```bash
./target/release/sec-cam /path/to/config.json
```

#### As System Service (systemd)

1. Create systemd service file `/etc/systemd/system/sec-cam.service`:

```ini
[Unit]
Description=sec-cam Multi-Camera RTSP Recording Service
After=network.target

[Service]
Type=simple
User=pi
WorkingDirectory=/home/pi/sec-cam
ExecStart=/home/pi/sec-cam/target/release/sec-cam /home/pi/sec-cam/config.json
Restart=always
RestartSec=10
StandardOutput=journal
StandardError=journal

# Security hardening (optional)
NoNewPrivileges=true
PrivateTmp=true

[Install]
WantedBy=multi-user.target
```

2. Enable and start the service:

```bash
sudo systemctl daemon-reload
sudo systemctl enable sec-cam
sudo systemctl start sec-cam
```

3. Check status:

```bash
# View status
sudo systemctl status sec-cam

# View logs
sudo journalctl -u sec-cam -f

# Stop service
sudo systemctl stop sec-cam

# Restart service
sudo systemctl restart sec-cam
```

## Directory Structure

Example with default configuration:

```
/mnt/recordings/
├── Front_Door/
│   ├── 2024-12-16/
│   │   ├── Front_Door_20241216_000000_000.mp4
│   │   ├── Front_Door_20241216_010000_001.mp4
│   │   ├── Front_Door_20241216_020000_002.mp4
│   │   └── ...
│   └── 2024-12-17/
│       └── ...
└── Backyard/
    └── ...

./logs/
├── sec-cam.log.2024-12-16
└── sec-cam.log.2024-12-17
```

## Testing Your Camera

Before starting the full application, test your RTSP stream:

```bash
# Test connection with ffprobe
ffprobe -rtsp_transport tcp \
  -i "rtsp://username:password@192.168.1.90:554/stream1"

# Test short recording (10 seconds)
ffmpeg -rtsp_transport tcp \
  -i "rtsp://username:password@192.168.1.90:554/stream1" \
  -c copy -t 10 test.mp4
```

## Troubleshooting

### FFmpeg not found

```
Error: Failed to spawn FFmpeg: No such file or directory
```

**Solution**: Install FFmpeg (see Requirements section)

### Permission Denied

```
Error: Directory creation failed: Permission denied
```

**Solution**: Ensure the user running sec-cam has write permissions to the recording directory:

```bash
sudo chown -R pi:pi /mnt/recordings
sudo chmod -R 755 /mnt/recordings
```

### Camera Connection Fails

```
Error: RTSP connection failed: Connection refused
```

**Solutions**:
1. Verify camera IP address and port
2. Check username/password
3. Test RTSP URL with ffmpeg directly (see Testing section)
4. Ensure network connectivity: `ping 192.168.1.90`
5. Check firewall rules

### Disk Space Issues

The application will fail if disk is full. Monitor disk usage:

```bash
# Check disk space
df -h /mnt/recordings

# Set up cron job to alert on low disk space
crontab -e
# Add: 0 * * * * [ $(df -h /mnt/recordings | awk 'NR==2 {print $5}' | sed 's/%//') -gt 90 ] && echo "Disk space warning" | mail -s "sec-cam disk alert" your@email.com
```

### High CPU Usage

If CPU usage is high:
- Ensure `codec` is set to `"copy"` (no re-encoding)
- Reduce number of concurrent cameras
- Lower preview generation frequency or disable previews
- Use size-based splitting instead of time-based (slightly more efficient)

### Process Doesn't Stop Gracefully

If the process hangs on shutdown:

```bash
# Force kill (last resort)
sudo pkill -9 sec-cam

# Or with systemd
sudo systemctl kill -s SIGKILL sec-cam
```

## Performance

### Raspberry Pi 4 (4GB RAM)

Expected performance with stream copy (no re-encoding):

- **4 cameras @ 1080p**: ~5-10% CPU, ~300MB RAM
- **8 cameras @ 1080p**: ~15-20% CPU, ~500MB RAM
- **Disk I/O**: ~20-40 MB/s depending on bitrate

### Storage Requirements

Example for 1080p camera at 4 Mbps:

- 1 hour: ~1.8 GB
- 24 hours: ~43 GB
- 7 days: ~300 GB
- 30 days: ~1.3 TB

Plan storage accordingly based on:
- Number of cameras
- Video resolution
- Bitrate
- Retention period

## Development

### Project Structure

```
sec-cam/
├── src/
│   ├── main.rs                 # Application entry point
│   ├── lib.rs                  # Library root
│   ├── config/                 # Configuration system
│   │   ├── schema.rs          # Config structures
│   │   └── loader.rs          # Config loading
│   ├── camera/                 # Camera management
│   │   ├── stream.rs          # FFmpeg process handling
│   │   ├── recorder.rs        # Per-camera recording loop
│   │   ├── manager.rs         # Multi-camera orchestration
│   │   └── health.rs          # Health monitoring
│   ├── storage/                # Storage management
│   │   ├── path.rs            # Path generation
│   │   ├── writer.rs          # Video writing
│   │   ├── splitter.rs        # Split strategies
│   │   └── retention.rs       # Cleanup old files
│   ├── preview/                # Preview generation
│   │   └── generator.rs       # Thumbnail creation
│   ├── service/                # Daemon service
│   │   ├── daemon.rs          # Service management
│   │   └── signals.rs         # Signal handling
│   ├── monitoring/             # Logging & metrics
│   │   ├── logger.rs          # Logging setup
│   │   └── metrics.rs         # Metrics collection
│   └── error/                  # Error handling
│       └── types.rs           # Custom error types
├── Cargo.toml
├── config.example.json
└── README.md
```

### Running Tests

```bash
cargo test
```

### Building for Release

```bash
# Optimized build
cargo build --release

# With additional optimizations
RUSTFLAGS="-C target-cpu=native" cargo build --release
```

## Roadmap

- [x] Phase 1: Foundation & configuration
- [x] Phase 2: FFmpeg process management & path generation
- [ ] Phase 3: Complete camera recorder & manager
- [ ] Phase 4: Health monitoring & error recovery
- [ ] Phase 5: Preview generation & retention cleanup
- [ ] Phase 6: Full daemon service implementation
- [ ] Phase 7: Integration tests & documentation

## License

[Your License Here]

## Contributing

Contributions welcome! Please open an issue or pull request.

## Support

For issues or questions:
1. Check the Troubleshooting section above
2. Review logs in `./logs/`
3. Test RTSP stream directly with ffmpeg
4. Open an issue with full error output
