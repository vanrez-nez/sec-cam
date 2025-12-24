# WebRTC Live Preview Setup Guide

This guide explains how to set up and test the WebRTC live preview feature for security cameras.

## Overview

The system now supports two preview modes for cameras:
- **Static Mode**: Periodic JPEG snapshots (existing functionality)
- **Live Mode**: Real-time WebRTC video streaming (<1 second latency)

## Architecture

```
Camera (RTSP) → MediaMTX → WebRTC ← Browser
                    ↕
               API Server (Session Management)
                    ↕
                 Database (Session Tracking)
```

## Prerequisites

1. **Docker & Docker Compose** installed
2. **JWT Secret** configured (see main README)
3. **Camera** with RTSP stream or use the included simulator

## Quick Start with Docker

### 1. Start All Services

```bash
# Start MediaMTX, camera simulator, API, and recorder
docker-compose up -d

# View logs
docker-compose logs -f
```

This will start:
- **MediaMTX** on ports 8554 (RTSP), 8888 (HLS), 8889 (WebRTC), 9997 (API)
- **Camera Simulator** publishing test stream to `rtsp://mediamtx:8554/test_camera`
- **API Server** on port 4040
- **Recorder** service

### 2. Configure a Live Preview Camera

Edit `config.json` and add a camera with live preview:

```json
{
  "mediamtx": {
    "enabled": true,
    "host": "localhost",
    "rtsp_port": 8554,
    "webrtc_port": 8889,
    "api_port": 9997
  },
  "cameras": [
    {
      "id": "test_camera",
      "name": "Test Camera",
      "enabled": true,
      "rtsp_url": "rtsp://localhost:8554/test_camera",
      "username": "",
      "password": "",
      "recording": {
        "enabled": false,
        "split_method": "time",
        "split_value": "1h",
        "codec": "copy",
        "container": "mp4"
      },
      "preview": {
        "enabled": true,
        "mode": "live",
        "interval": "5m",
        "resolution": "640x480",
        "quality": 85
      },
      "retention": {
        "enabled": false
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

### 3. Access the Web UI

1. Open browser to `http://localhost:4040`
2. Login with your credentials
3. Navigate to the cameras page
4. You should see the test camera with live WebRTC streaming

## Manual Setup (Without Docker)

### 1. Install MediaMTX

```bash
# Download latest release from https://github.com/bluenviron/mediamtx/releases
wget https://github.com/bluenviron/mediamtx/releases/latest/download/mediamtx_<version>_linux_amd64.tar.gz
tar -xzf mediamtx_<version>_linux_amd64.tar.gz
```

### 2. Use MediaMTX Config

```bash
# Copy the Docker config for standalone use
cp docker/mediamtx.yml mediamtx.yml

# Start MediaMTX
./mediamtx
```

### 3. Start API Server

```bash
# Make sure DATABASE_URL and JWT_SECRET are set
export DATABASE_URL="sqlite://./sec-cam-api.db"
export JWT_SECRET="your_64_char_hex_secret"

# Build and run
cargo run --bin sec-cam-api
```

### 4. Verify MediaMTX Integration

Check the API logs for:
```
MediaMTX is healthy and ready
Created/updated MediaMTX path for camera test_camera
```

## Testing

### Verify MediaMTX is Running

```bash
# Check MediaMTX health
curl http://localhost:9997/v3/config/global/get

# List active paths
curl http://localhost:9997/v3/paths/list
```

### Test WebRTC Endpoint

```bash
# Get WebRTC info for a camera (requires authentication)
curl -H "Authorization: Bearer <your-jwt-token>" \
  http://localhost:4040/api/v1/cameras/test_camera/webrtc/info

# Expected response:
# {"whep_url":"http://localhost:8889/test_camera/whep"}
```

### Test with Real Camera

Replace the test camera configuration with your actual camera:

```json
{
  "id": "front_door",
  "name": "Front Door",
  "rtsp_url": "rtsp://192.168.1.100:554/stream1",
  "username": "admin",
  "password": "your-camera-password",
  "preview": {
    "enabled": true,
    "mode": "live",
    "interval": "5m",
    "resolution": "640x480",
    "quality": 85
  }
}
```

## Configuration Options

### MediaMTX Config

```json
{
  "mediamtx": {
    "enabled": true,        // Enable/disable MediaMTX integration
    "host": "localhost",    // MediaMTX host (use service name in Docker)
    "rtsp_port": 8554,     // RTSP ingest port
    "webrtc_port": 8889,   // WebRTC serving port
    "api_port": 9997       // HTTP API port
  }
}
```

### Preview Modes

**Live Mode** (WebRTC):
```json
{
  "preview": {
    "enabled": true,
    "mode": "live",
    "interval": "5m",       // Not used for live mode
    "resolution": "640x480",
    "quality": 85
  }
}
```

**Static Mode** (JPEG snapshots):
```json
{
  "preview": {
    "enabled": true,
    "mode": "static",
    "interval": "5m",       // How often to capture snapshots
    "resolution": "640x480",
    "quality": 85
  }
}
```

## Troubleshooting

### WebRTC Connection Fails

**Symptom**: Loading spinner never stops, or error message appears

**Solutions**:
1. Check MediaMTX is running:
   ```bash
   curl http://localhost:9997/v3/config/global/get
   ```

2. Verify camera path exists:
   ```bash
   curl http://localhost:9997/v3/paths/list
   ```

3. Check API logs for errors:
   ```bash
   docker-compose logs api
   ```

4. Verify firewall allows port 8889 (WebRTC)

### Camera Not Streaming

**Symptom**: MediaMTX is running but no video in browser

**Solutions**:
1. Check camera RTSP URL is accessible:
   ```bash
   ffprobe rtsp://your-camera-ip:554/stream1
   ```

2. Verify MediaMTX can connect to camera:
   ```bash
   docker-compose logs mediamtx | grep test_camera
   ```

3. Check camera credentials are correct in config

### High Latency

**Symptom**: Video stream has >2 second delay

**Solutions**:
1. Verify you're using WebRTC (not HLS):
   - Check preview mode is set to "live"
   - Browser should show WebRTC player, not image refreshing

2. Check network bandwidth between camera and MediaMTX

3. Consider lowering camera resolution/bitrate

### MediaMTX Health Check Fails

**Symptom**: API logs show "MediaMTX is enabled but not responding"

**Solutions**:
1. In Docker: Use service name instead of localhost:
   ```json
   {
     "mediamtx": {
       "host": "mediamtx",  // Not "localhost"
       ...
     }
   }
   ```

2. Verify MediaMTX container is running:
   ```bash
   docker-compose ps mediamtx
   ```

3. Check MediaMTX logs for errors:
   ```bash
   docker-compose logs mediamtx
   ```

## Performance Notes

- **Concurrent Viewers**: MediaMTX can handle 2-10 concurrent viewers per camera
- **Latency**: Expect <1 second with WebRTC
- **Bandwidth**: WebRTC uses camera's original bitrate (no transcoding)
- **CPU Usage**: Minimal on API server (MediaMTX handles streaming)

## Session Cleanup

The system automatically cleans up stale WebRTC sessions:
- Cleanup runs every 60 seconds
- Sessions older than 5 minutes are removed
- View active sessions in the database:
  ```bash
  sqlite3 sec-cam-api.db "SELECT * FROM stream_sessions"
  ```

## Database Migration

The WebRTC feature requires a database migration:

```sql
-- 005_stream_sessions.sql (applied automatically)
CREATE TABLE stream_sessions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    session_id TEXT NOT NULL UNIQUE,
    camera_id TEXT NOT NULL,
    started_at DATETIME NOT NULL,
    last_activity DATETIME NOT NULL,
    ended_at DATETIME,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);
```

## Switching Between Modes

You can change preview mode without restarting:

1. Edit `config.json` and change `preview.mode`
2. Restart API server:
   ```bash
   docker-compose restart api
   ```
3. Refresh browser

Changes take effect immediately for new connections.

## Docker Compose Services

The `docker-compose.yml` includes:

- **mediamtx**: RTSP/WebRTC gateway
- **camera-simulator**: FFmpeg-based test stream
- **api**: REST API with WebRTC integration
- **recorder**: Video recording service

All services share the same network for communication.
