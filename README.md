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

### Core Recording
- **Multi-camera support**: Record from N cameras simultaneously via RTSP
- **FFmpeg-based**: Uses FFmpeg for efficient stream copying (no re-encoding)
- **Flexible splitting**: Time-based (e.g., 1 hour) OR size-based (e.g., 1GB) video splitting
- **Auto-recovery**: Automatic restart on connection failures with exponential backoff
- **Rolling retention**: Automatically delete old recordings based on configurable retention period
- **Preview generation**: Generate thumbnail snapshots at configurable intervals
- **Headless daemon**: Runs as background service with graceful shutdown
- **Lightweight**: Minimal CPU usage with stream copy, perfect for Raspberry Pi

### Web Management API
- **REST API**: Full HTTP API for camera and recording management
- **JWT Authentication**: Secure token-based authentication with RBAC
- **User Roles**: Admin (full access) and Viewer (read-only) roles
- **Video Streaming**: HTTP range-based video streaming with seek support
- **Export System**: Create custom video exports with format/resolution/speed control
- **Web UI**: Modern Lit-based web interface with responsive design

### Security
- **Argon2id Password Hashing**: Industry-standard password security
- **JWT Tokens**: Secure token-based authentication
- **Role-Based Access Control**: Fine-grained permissions
- **Session Management**: Configurable token expiration per user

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
├── crates/
│   ├── sec-cam/                # Recorder binary
│   │   └── src/
│   │       ├── main.rs         # Recorder entry point
│   │       ├── camera/         # Camera management
│   │       ├── storage/        # Storage management
│   │       ├── preview/        # Preview generation
│   │       └── ...
│   ├── sec-cam-api/            # API server binary
│   │   └── src/
│   │       ├── main.rs         # API entry point + CLI
│   │       ├── api/            # API routes
│   │       │   ├── auth.rs    # Authentication endpoints
│   │       │   ├── cameras.rs # Camera management
│   │       │   ├── config.rs  # Configuration endpoints
│   │       │   ├── recordings.rs # Recording endpoints
│   │       │   └── exports.rs  # Export endpoints
│   │       ├── auth/           # Authentication system
│   │       │   ├── jwt.rs     # JWT token handling
│   │       │   ├── password.rs # Argon2id hashing
│   │       │   └── middleware.rs # Auth middleware
│   │       ├── db/             # Database layer
│   │       │   ├── models.rs  # Data models
│   │       │   └── queries.rs # SQL queries
│   │       └── exports/        # Export job system
│   │           ├── worker.rs  # Worker pool
│   │           └── ffmpeg.rs  # FFmpeg export
│   └── sec-cam-common/         # Shared library
│       └── src/
│           ├── config/         # Configuration schema
│           └── ...
├── web-manager/                # Web UI (Lit + TypeScript)
│   ├── src/
│   │   ├── components/        # Lit web components
│   │   │   ├── base/         # Reusable components
│   │   │   ├── login-view.ts # Auth UI
│   │   │   └── ...
│   │   ├── services/         # Business logic
│   │   │   └── auth-service.ts # Auth service
│   │   ├── utils/            # Utilities
│   │   │   ├── api-client.ts # API client
│   │   │   └── toast-manager.ts
│   │   └── types/            # TypeScript types
│   │       └── auth.ts       # Auth types
│   └── ...
├── migrations/                 # Database migrations
│   ├── 001_recordings.sql
│   ├── 002_export_jobs.sql
│   └── 003_users_auth.sql
├── Cargo.toml                 # Workspace config
├── config.example.json
├── API.md                     # API documentation
├── API_REFERENCE.md           # API quick reference
└── README.md                  # This file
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

### Backend (Recording System)
- [x] Phase 1: Foundation & configuration
- [x] Phase 2: FFmpeg process management & path generation
- [x] Phase 3: Camera recorder & manager
- [x] Phase 4: Health monitoring & error recovery
- [x] Phase 5: Preview generation & retention cleanup
- [x] Phase 6: Daemon service implementation

### API Server
- [x] REST API endpoints (cameras, config, recordings, exports)
- [x] JWT authentication system
- [x] User management CLI
- [x] Role-based access control (RBAC)
- [x] Video streaming with HTTP range support
- [x] Async export job system with worker pool
- [x] SQLite database backend
- [x] Auto-indexing system for recordings

### Web UI
- [x] Authentication flow with JWT
- [x] Login page with security features
- [x] Camera grid view (with mock data)
- [x] Theme switcher (light/dark mode)
- [x] Responsive design
- [x] Toast notification system
- [ ] Live camera status integration
- [ ] Recording browser with filtering
- [ ] Export manager UI
- [ ] User management interface (admin only)

## License

[Your License Here]

## Contributing

Contributions welcome! Please open an issue or pull request.

## API & Web UI

### Starting the API Server

See [API.md](./API.md) for complete API documentation.

**Quick Start:**
```bash
# 1. Generate JWT secret
cargo run --bin sec-cam-api generate-secret

# 2. Set environment variable
export JWT_SECRET=<generated-secret>

# 3. Create admin user
cargo run --bin sec-cam-api create-user

# 4. Start API server
cargo run --bin sec-cam-api
```

**API Available at:** `http://localhost:8080/api/v1`

### Web UI

See [web-manager/README.md](./web-manager/README.md) for frontend documentation.

**Quick Start:**
```bash
cd web-manager
npm install
npm run dev
```

**Web UI Available at:** `http://localhost:3000`

### CLI User Management

```bash
# Generate JWT secret
cargo run --bin sec-cam-api generate-secret

# Create user
cargo run --bin sec-cam-api create-user --username admin --role admin

# List users
cargo run --bin sec-cam-api list-users

# Renew token expiration
cargo run --bin sec-cam-api renew-user --username admin --token-expiration 48

# Revoke user
cargo run --bin sec-cam-api revoke-user --username viewer1
```

## Documentation

- **[API.md](./API.md)** - Complete API documentation with examples
- **[API_REFERENCE.md](./API_REFERENCE.md)** - Quick API endpoint reference
- **[DOCKER.md](./DOCKER.md)** - Docker deployment guide
- **[TESTING.md](./TESTING.md)** - Testing guide
- **[web-manager/README.md](./web-manager/README.md)** - Web UI documentation

## Support

For issues or questions:
1. Check the documentation above
2. Review logs in `./logs/`
3. Test RTSP stream directly with ffmpeg
4. Check API server logs: `journalctl -u sec-cam-api -f`
5. Check browser console for frontend errors
6. Open an issue with full error output
