# Sec-Cam API Documentation

**Version:** 1.1.0
**Base URL:**
- Native: `http://localhost:8080/api/v1`
- Docker: `http://localhost:4040/api/v1`

**Protocol:** HTTP/REST
**Content-Type:** `application/json`

---

## Table of Contents

1. [Overview](#overview)
2. [Getting Started](#getting-started)
3. [Authentication](#authentication)
4. [Parameter Reference](#parameter-reference)
5. [Endpoints](#endpoints)
   - [Health Check](#health-check)
   - [Cameras](#cameras)
   - [Config](#config)
   - [Recordings](#recordings)
   - [Exports](#exports)
6. [Data Models](#data-models)
7. [Error Handling](#error-handling)
8. [Pagination](#pagination)
9. [Video Streaming](#video-streaming)
10. [Environment Configuration](#environment-configuration)

---

## Overview

The Sec-Cam API provides a RESTful interface for managing security cameras, recordings, streaming video content, and creating custom video exports. The API supports:

- **Camera management** - Create, update, delete, and monitor camera configurations
- **Configuration management** - Update global and storage settings via API
- **Recording management** - Advanced filtering and search across all recordings
- **HTTP Range-based video streaming** - Seeking support for live and recorded video
- **Asynchronous video exports** - Custom formats, resolutions, and speed adjustments
- **Real-time monitoring** - Live camera status and export job progress tracking
- **Pagination** - Efficient handling of large result sets

---

## Getting Started

### Starting the API Server

**Option 1: Using Docker (Recommended)**
```bash
# Start all services (API + recorder + simulator)
docker-compose up -d

# Start only the API
docker-compose up -d api

# View logs
docker-compose logs -f api

# API available at http://localhost:4040
```

**Option 2: Native Binary**
```bash
# Using cargo
CONFIG_PATH=./config.json cargo run --bin sec-cam-api

# With custom configuration
CONFIG_PATH=./config.json \
DATABASE_URL=sqlite://./data/sec-cam.db \
HOST=0.0.0.0 \
PORT=8080 \
cargo run --bin sec-cam-api
```

### Quick Test

**Docker:**
```bash
# Health check
curl http://localhost:4040/health

# List recordings
curl http://localhost:4040/api/v1/recordings

# List cameras
curl http://localhost:4040/api/v1/cameras
```

**Native:**
```bash
# Health check
curl http://localhost:8080/health

# List recordings
curl http://localhost:8080/api/v1/recordings

# List cameras
curl http://localhost:8080/api/v1/cameras
```

---

## Authentication

**Current Version:** JWT-based authentication with RBAC (Role-Based Access Control)

The API implements secure JWT authentication with two user roles:
- **Admin**: Full access to all endpoints (cameras, config, recordings, exports)
- **Viewer**: Read-only access to recordings and exports

### Quick Start

**1. Generate JWT Secret**
```bash
# Generate a secure random secret
cargo run --bin sec-cam-api generate-secret
# Output: JWT_SECRET=<base64-encoded-secret>
# Add this to your .env file
```

**2. Create Initial Admin User**
```bash
# Create admin user (interactive)
JWT_SECRET=<your-secret> cargo run --bin sec-cam-api create-user

# Or with parameters
JWT_SECRET=<your-secret> cargo run --bin sec-cam-api create-user \
  --username admin \
  --role admin \
  --token-expiration 24
```

**3. Login to Get Token**
```bash
# Login endpoint (no authentication required)
curl -X POST "http://localhost:8080/api/v1/auth/login" \
  -H "Content-Type: application/json" \
  -d '{
    "username": "admin",
    "password": "your-password"
  }'

# Response:
{
  "token": "eyJ0eXAiOiJKV1QiLCJhbGc...",
  "token_type": "Bearer",
  "expires_in": 86400,
  "user": {
    "username": "admin",
    "role": "admin",
    "created_at": "2025-12-19T10:00:00Z",
    "last_login": "2025-12-19T10:00:00Z"
  }
}
```

**4. Use Token in Requests**
```bash
# Include token in Authorization header
curl "http://localhost:8080/api/v1/cameras" \
  -H "Authorization: Bearer eyJ0eXAiOiJKV1QiLCJhbGc..."
```

### User Management CLI

**List All Users**
```bash
JWT_SECRET=<your-secret> cargo run --bin sec-cam-api list-users
```

**Create User**
```bash
# Interactive mode
JWT_SECRET=<your-secret> cargo run --bin sec-cam-api create-user

# With parameters
JWT_SECRET=<your-secret> cargo run --bin sec-cam-api create-user \
  --username viewer1 \
  --role viewer \
  --token-expiration 168  # 7 days
```

**Renew User Token Expiration**
```bash
JWT_SECRET=<your-secret> cargo run --bin sec-cam-api renew-user \
  --username admin \
  --token-expiration 48  # 48 hours
```

**Revoke User Access**
```bash
JWT_SECRET=<your-secret> cargo run --bin sec-cam-api revoke-user \
  --username viewer1
```

### Authentication Endpoints

#### `POST /api/v1/auth/login`

Authenticate user and receive JWT token.

**Request Body:**
```json
{
  "username": "admin",
  "password": "your-password"
}
```

**Response (200 OK):**
```json
{
  "token": "eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9...",
  "token_type": "Bearer",
  "expires_in": 86400,
  "user": {
    "username": "admin",
    "role": "admin",
    "created_at": "2025-12-19T10:00:00Z",
    "last_login": "2025-12-19T10:00:00Z"
  }
}
```

**Error Responses:**
- `401 Unauthorized` - Invalid credentials or disabled account
  ```json
  {
    "error": "Unauthorized: Invalid username or password"
  }
  ```

### Token Format

JWT tokens contain the following claims:
```json
{
  "sub": "admin",           // Username
  "role": "admin",          // User role (admin/viewer)
  "exp": 1734429600,        // Expiration timestamp
  "iat": 1734343200,        // Issued at timestamp
  "nbf": 1734343200         // Not before timestamp
}
```

### Role-Based Access Control

**Public Endpoints** (no authentication):
- `GET /health` - Health check
- `POST /api/v1/auth/login` - Login

**Authenticated Endpoints** (admin + viewer):
- `GET /api/v1/recordings/*` - View recordings
- `POST /api/v1/exports` - Create exports
- `GET /api/v1/exports/*` - View and download exports
- `DELETE /api/v1/exports/:job_id` - Cancel own exports

**Admin-Only Endpoints**:
- `GET /api/v1/cameras/*` - View cameras
- `POST /api/v1/cameras` - Create cameras
- `PUT /api/v1/cameras/:id` - Update cameras
- `DELETE /api/v1/cameras/:id` - Delete cameras
- `POST /api/v1/cameras/:id/enable` - Enable cameras
- `POST /api/v1/cameras/:id/disable` - Disable cameras
- `GET /api/v1/config/*` - View configuration
- `PUT /api/v1/config/*` - Update configuration

### Security Features

**Password Hashing:**
- Algorithm: Argon2id (Password Hashing Competition winner)
- Default parameters: memory=19456 KB, iterations=2, parallelism=1
- Automatic salt generation per user

**Token Security:**
- Algorithm: HS256 (HMAC-SHA256)
- Per-user configurable expiration (1-720 hours)
- Tokens include issued-at and not-before claims
- Secret key must be 32+ characters (base64-encoded)

**Best Practices:**
- Store `JWT_SECRET` in environment variables, never in code
- Use HTTPS in production to protect tokens in transit
- Implement token refresh mechanism for long-running sessions
- Regularly rotate JWT secrets
- Use strong passwords (8+ characters, mixed case, numbers, symbols)

### Environment Variables

```bash
# Required for authentication
JWT_SECRET=<base64-encoded-secret>  # Generate with: generate-secret command

# Optional database location
DATABASE_URL=sqlite://./sec-cam-api.db
```

### Migration from Unauthenticated

If upgrading from a version without authentication:

1. Generate JWT secret: `cargo run --bin sec-cam-api generate-secret`
2. Add `JWT_SECRET` to environment
3. Create initial admin user: `cargo run --bin sec-cam-api create-user`
4. Update API clients to include `Authorization: Bearer <token>` header
5. Implement login flow in frontend applications

### Frontend Integration

See [web-manager/README.md](./web-manager/README.md) for details on the web UI authentication implementation, including:
- Login component with password visibility toggle
- JWT token storage in sessionStorage
- Automatic token validation
- Session expiry handling with toast notifications
- Client-side rate limiting

---

## Parameter Reference

This section documents all possible values for enumerated parameters used throughout the API.

### Export Status Values

Used in export job responses and filtering.

| Value | Description |
|-------|-------------|
| `pending` | Job created, waiting in queue |
| `queued` | Job added to worker queue, will start soon |
| `processing` | Currently being processed by FFmpeg |
| `completed` | Successfully completed, ready for download |
| `failed` | Processing failed (check `error_message` field) |
| `cancelled` | Job was cancelled by user or system |

**Used in:**
- Export job responses (`status` field)
- `GET /api/v1/exports` query parameter (`status`)

**Example:**
```bash
# Filter completed exports
curl "http://localhost:3000/api/v1/exports?status=completed"
```

---

### Recording Status Values

Used in recording responses and filtering.

| Value | Description |
|-------|-------------|
| `active` | Recording is available and accessible (default) |
| `deleted` | Recording has been marked for deletion |
| `corrupted` | Recording file is corrupted or unreadable |

**Used in:**
- Recording responses (`status` field)
- `GET /api/v1/recordings` query parameter (`status`)

**Example:**
```bash
# Get only active recordings
curl "http://localhost:3000/api/v1/recordings?status=active"
```

---

### Output Format Values

Video export format options.

| Value | Description | Container | Compatibility |
|-------|-------------|-----------|---------------|
| `mp4` | MPEG-4 Part 14 (default) | MP4 | Excellent - plays everywhere |
| `mkv` | Matroska | MKV | Very good - supports all codecs |
| `webm` | WebM | WebM | Good - optimized for web streaming |

**Used in:**
- `POST /api/v1/exports` request body (`output_format`)

**Codec details:**
- **MP4**: H.264 video + AAC audio (most compatible)
- **MKV**: H.264 video + AAC audio (larger feature set)
- **WebM**: VP9 video + Opus audio (web-optimized)

**Example:**
```bash
# Create export in MKV format
curl -X POST "http://localhost:3000/api/v1/exports" \
  -H "Content-Type: application/json" \
  -d '{
    "camera_id": "test-camera-01",
    "start_time": "2025-12-16T10:00:00Z",
    "duration_secs": 3600,
    "output_format": "mkv"
  }'
```

---

### Sort Order Values

Sorting direction for list endpoints.

| Value | Description |
|-------|-------------|
| `asc` | Ascending order (oldest first, smallest first) |
| `desc` | Descending order (newest first, largest first) |

**Used in:**
- `GET /api/v1/recordings` query parameter (`order`)

**Example:**
```bash
# Get oldest recordings first
curl "http://localhost:3000/api/v1/recordings?sort_by=start_time&order=asc"
```

---

### Speed Factor Range

Playback speed multiplier for exports.

| Range | Description | Use Case |
|-------|-------------|----------|
| `0.25` | 4x slow motion | Detailed analysis |
| `0.5` | 2x slow motion | Slow review |
| `1.0` | Normal speed (default) | Standard playback |
| `2.0` | 2x speed | Quick review |
| `4.0` | 4x timelapse | Fast overview |

**Validation:**
- Minimum: `0.25`
- Maximum: `4.0`
- Must be a positive number

**Used in:**
- `POST /api/v1/exports` request body (`speed_factor`)

**Formula:**
```
output_duration = input_duration / speed_factor

Examples:
- 1 hour at 2.0x = 30 minutes output
- 1 hour at 0.5x = 2 hours output
```

**Example:**
```bash
# Create timelapse (4x speed)
curl -X POST "http://localhost:3000/api/v1/exports" \
  -H "Content-Type: application/json" \
  -d '{
    "camera_id": "test-camera-01",
    "start_time": "2025-12-16T00:00:00Z",
    "duration_secs": 86400,
    "speed_factor": 4.0
  }'
```

---

### Resolution Format

Video resolution specification.

**Format:** `WIDTHxHEIGHT`

**Common values:**
- `3840x2160` - 4K Ultra HD
- `2560x1440` - 2K / 1440p
- `1920x1080` - Full HD / 1080p
- `1280x720` - HD / 720p
- `640x480` - SD / 480p

**Validation:**
- Must contain exactly one `x` character
- Width and height must be positive integers
- No spaces allowed

**Used in:**
- `POST /api/v1/exports` request body (`resolution`)
- Recording metadata (`resolution` field)

**Notes:**
- Omit `resolution` parameter to keep original size
- Downscaling (smaller output) is faster than upscaling
- Aspect ratio is preserved (may add letterboxing)

**Example:**
```bash
# Export with 720p resolution
curl -X POST "http://localhost:3000/api/v1/exports" \
  -H "Content-Type: application/json" \
  -d '{
    "camera_id": "test-camera-01",
    "start_time": "2025-12-16T10:00:00Z",
    "duration_secs": 3600,
    "resolution": "1280x720"
  }'
```

---

### Duration Limits

Maximum durations for various operations.

| Operation | Limit | Value | Reason |
|-----------|-------|-------|--------|
| Export duration | 24 hours | `86400` seconds | Processing time and storage |
| Export TTL | 24 hours | `86400` seconds | Automatic cleanup of old exports |

**Example error:**
```json
{
  "error": "Invalid input",
  "details": "Export duration cannot exceed 24 hours"
}
```

---

### Quick Reference Table

A summary of all enumerated parameter values for quick lookup.

| Parameter | Valid Values | Default | Where Used |
|-----------|--------------|---------|------------|
| **Export Status** | `pending`, `queued`, `processing`, `completed`, `failed`, `cancelled` | - | Export responses, `GET /exports?status=` |
| **Recording Status** | `active`, `deleted`, `corrupted` | `active` | Recording responses, `GET /recordings?status=` |
| **Output Format** | `mp4`, `mkv`, `webm` | `mp4` | `POST /exports` body |
| **Sort Order** | `asc`, `desc` | `desc` | `GET /recordings?order=` |
| **Speed Factor** | `0.25` - `4.0` (float) | `1.0` | `POST /exports` body |
| **Resolution** | `WIDTHxHEIGHT` format (e.g., `1920x1080`) | original | `POST /exports` body |
| **Duration Limit** | Max `86400` seconds (24 hours) | - | `POST /exports` validation |
| **Page Size** | `1` - `1000` | `50` | All paginated endpoints |

---

## Endpoints

### Health Check

#### `GET /health`

Check API server health status.

**Response:**
```
OK
```

**Status Codes:**
- `200 OK` - Server is healthy

**Example:**
```bash
curl http://localhost:8080/health
```

---

### Cameras

Manage camera configurations and view camera status.

#### `GET /api/v1/cameras`

List all cameras with their current status information.

**Response:**
```json
[
  {
    "id": "test-camera-01",
    "name": "Front Door Camera",
    "enabled": true,
    "rtsp_url": "rtsp://192.168.1.90:554/stream1",
    "username": "admin",
    "password": "********",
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
      "resolution": "1280x720",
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
    },
    "status": {
      "camera_id": "test-camera-01",
      "camera_name": "Front Door Camera",
      "enabled": true,
      "recording_state": "recording",
      "last_heartbeat": 1734343200,
      "error_message": null,
      "updated_at": 1734343200
    }
  }
]
```

**Status Codes:**
- `200 OK` - Success
- `500 Internal Server Error` - Server error

**Example:**
```bash
curl "http://localhost:8080/api/v1/cameras"
```

---

#### `GET /api/v1/cameras/:id`

Get a specific camera configuration and status.

**Path Parameters:**

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `id` | string | Yes | Camera ID |

**Response:**
Same structure as list endpoint, but returns a single camera object.

**Status Codes:**
- `200 OK` - Success
- `404 Not Found` - Camera not found
- `500 Internal Server Error` - Server error

**Example:**
```bash
curl "http://localhost:8080/api/v1/cameras/test-camera-01"
```

---

#### `POST /api/v1/cameras`

Create a new camera.

**Request Body:**
```json
{
  "id": "test-camera-02",
  "name": "Backyard Camera",
  "enabled": true,
  "rtsp_url": "rtsp://192.168.1.91:554/stream1",
  "username": "admin",
  "password": "password123",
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
    "resolution": "1280x720",
    "quality": 85
  },
  "retention": {
    "enabled": true,
    "max_storage_mb": 512000,
    "min_free_space_mb": 102400,
    "max_disk_usage_percent": 90,
    "check_interval": "1h"
  },
  "reconnect": {
    "max_attempts": 10,
    "initial_delay_secs": 5,
    "max_delay_secs": 300,
    "backoff_multiplier": 2.0
  }
}
```

**Validation Rules:**
- `id` must be unique and non-empty
- `name` must be non-empty
- `rtsp_url` must be non-empty
- `split_method` must be "time" or "size"
- `split_value` must be valid duration (e.g., "1h", "30m") or size (e.g., "1GB", "500MB")
- `resolution` must be in format `WIDTHxHEIGHT`
- `interval` and `check_interval` must be valid durations

**Response (201 Created):**
Returns the created camera with `status: null`.

**Status Codes:**
- `201 Created` - Camera created successfully
- `400 Bad Request` - Invalid parameters or camera ID already exists
- `500 Internal Server Error` - Server error

**Example:**
```bash
curl -X POST "http://localhost:8080/api/v1/cameras" \
  -H "Content-Type: application/json" \
  -d '{
    "id": "test-camera-02",
    "name": "Backyard Camera",
    "enabled": true,
    "rtsp_url": "rtsp://192.168.1.91:554/stream1",
    "username": "admin",
    "password": "password123",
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
      "resolution": "1280x720",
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
  }'
```

---

#### `PUT /api/v1/cameras/:id`

Update an existing camera configuration. All fields are optional - only provided fields will be updated.

**Path Parameters:**

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `id` | string | Yes | Camera ID |

**Request Body:**
```json
{
  "name": "Front Door Camera (Updated)",
  "enabled": false,
  "rtsp_url": "rtsp://192.168.1.90:554/stream2"
}
```

**All Request Parameters (all optional):**

| Parameter | Type | Description |
|-----------|------|-------------|
| `name` | string | Camera display name |
| `enabled` | boolean | Enable/disable camera |
| `rtsp_url` | string | RTSP stream URL |
| `username` | string | RTSP authentication username |
| `password` | string | RTSP authentication password |
| `recording` | object | Recording configuration |
| `preview` | object | Preview/snapshot configuration |
| `retention` | object | Retention policy configuration |
| `reconnect` | object | Reconnection settings |

**Response:**
Returns the updated camera with current status.

**Status Codes:**
- `200 OK` - Camera updated successfully
- `400 Bad Request` - Invalid parameters or validation error
- `404 Not Found` - Camera not found
- `500 Internal Server Error` - Server error

**Example:**
```bash
curl -X PUT "http://localhost:8080/api/v1/cameras/test-camera-01" \
  -H "Content-Type: application/json" \
  -d '{
    "enabled": false,
    "name": "Front Door (Maintenance)"
  }'
```

---

#### `DELETE /api/v1/cameras/:id`

Delete a camera configuration.

**Path Parameters:**

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `id` | string | Yes | Camera ID |

**Response:**
```json
{
  "message": "Camera deleted successfully",
  "camera_id": "test-camera-01"
}
```

**Status Codes:**
- `200 OK` - Camera deleted successfully
- `404 Not Found` - Camera not found
- `500 Internal Server Error` - Server error

**Example:**
```bash
curl -X DELETE "http://localhost:8080/api/v1/cameras/test-camera-01"
```

---

#### `POST /api/v1/cameras/:id/enable`

Enable a camera.

**Path Parameters:**

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `id` | string | Yes | Camera ID |

**Response:**
Returns the camera with `enabled: true` and current status.

**Status Codes:**
- `200 OK` - Camera enabled successfully
- `404 Not Found` - Camera not found
- `500 Internal Server Error` - Server error

**Example:**
```bash
curl -X POST "http://localhost:8080/api/v1/cameras/test-camera-01/enable"
```

---

#### `POST /api/v1/cameras/:id/disable`

Disable a camera.

**Path Parameters:**

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `id` | string | Yes | Camera ID |

**Response:**
Returns the camera with `enabled: false` and current status.

**Status Codes:**
- `200 OK` - Camera disabled successfully
- `404 Not Found` - Camera not found
- `500 Internal Server Error` - Server error

**Example:**
```bash
curl -X POST "http://localhost:8080/api/v1/cameras/test-camera-01/disable"
```

---

### Config

Manage system configuration settings.

#### `GET /api/v1/config`

Get the complete system configuration including global settings, storage settings, and all camera configurations.

**Response:**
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
    "base_directory": "./recordings",
    "directory_structure": "{camera_name}/{date}",
    "filename_pattern": "{camera_name}_{timestamp}.mp4"
  },
  "cameras": [...]
}
```

**Status Codes:**
- `200 OK` - Success
- `500 Internal Server Error` - Server error

**Example:**
```bash
curl "http://localhost:8080/api/v1/config"
```

---

#### `GET /api/v1/config/global`

Get global system settings.

**Response:**
```json
{
  "log_level": "info",
  "log_directory": "./logs",
  "max_log_files": 7,
  "health_check_interval_secs": 30,
  "max_restart_attempts": 5,
  "restart_backoff_secs": [5, 10, 30, 60, 300]
}
```

**Status Codes:**
- `200 OK` - Success
- `500 Internal Server Error` - Server error

**Example:**
```bash
curl "http://localhost:8080/api/v1/config/global"
```

---

#### `PUT /api/v1/config/global`

Update global system settings. All fields are optional.

**Request Body:**
```json
{
  "log_level": "debug",
  "max_log_files": 14,
  "health_check_interval_secs": 60
}
```

**Request Parameters (all optional):**

| Parameter | Type | Description |
|-----------|------|-------------|
| `log_level` | string | Logging level (trace, debug, info, warn, error) |
| `log_directory` | string | Directory for log files |
| `max_log_files` | integer | Maximum number of log files to keep |
| `health_check_interval_secs` | integer | Health check interval in seconds |
| `max_restart_attempts` | integer | Maximum camera restart attempts |
| `restart_backoff_secs` | array | Backoff delays in seconds for restarts |

**Response:**
Returns the updated global configuration.

**Status Codes:**
- `200 OK` - Configuration updated successfully
- `400 Bad Request` - Invalid parameters
- `500 Internal Server Error` - Server error

**Example:**
```bash
curl -X PUT "http://localhost:8080/api/v1/config/global" \
  -H "Content-Type: application/json" \
  -d '{
    "log_level": "debug",
    "max_log_files": 14
  }'
```

---

#### `GET /api/v1/config/storage`

Get storage configuration.

**Response:**
```json
{
  "base_directory": "./recordings",
  "directory_structure": "{camera_name}/{date}",
  "filename_pattern": "{camera_name}_{timestamp}.mp4"
}
```

**Status Codes:**
- `200 OK` - Success
- `500 Internal Server Error` - Server error

**Example:**
```bash
curl "http://localhost:8080/api/v1/config/storage"
```

---

#### `PUT /api/v1/config/storage`

Update storage configuration. All fields are optional.

**Request Body:**
```json
{
  "base_directory": "/var/lib/sec-cam/recordings",
  "directory_structure": "{camera_name}/{year}/{month}"
}
```

**Request Parameters (all optional):**

| Parameter | Type | Description |
|-----------|------|-------------|
| `base_directory` | string | Root directory for recordings |
| `directory_structure` | string | Directory structure template (supports {camera_name}, {date}, {year}, {month}, {day}) |
| `filename_pattern` | string | Filename template (supports {camera_name}, {timestamp}) |

**Response:**
Returns the updated storage configuration.

**Status Codes:**
- `200 OK` - Configuration updated successfully
- `400 Bad Request` - Invalid parameters
- `500 Internal Server Error` - Server error

**Example:**
```bash
curl -X PUT "http://localhost:8080/api/v1/config/storage" \
  -H "Content-Type: application/json" \
  -d '{
    "base_directory": "/var/lib/sec-cam/recordings"
  }'
```

---

### Recordings

#### `GET /api/v1/recordings`

List all recordings with optional filtering, sorting, and pagination.

**Query Parameters:**

| Parameter | Type | Required | Default | Description |
|-----------|------|----------|---------|-------------|
| `camera_id` | string | No | - | Filter by specific camera ID |
| `start_date` | ISO 8601 | No | - | Filter recordings from this date onwards |
| `end_date` | ISO 8601 | No | - | Filter recordings up to this date |
| `min_duration` | integer | No | - | Minimum duration in seconds |
| `max_duration` | integer | No | - | Maximum duration in seconds |
| `min_size` | integer | No | - | Minimum file size in bytes |
| `max_size` | integer | No | - | Maximum file size in bytes |
| `status` | string | No | `active` | Recording status (see [Recording Status Values](#recording-status-values)) |
| `page` | integer | No | `1` | Page number for pagination |
| `per_page` | integer | No | `50` | Results per page (max: 1000) |
| `sort_by` | string | No | `start_time` | Sort field |
| `order` | string | No | `desc` | Sort order (see [Sort Order Values](#sort-order-values)) |

**Valid status values:**
- `active` - Available recordings (default)
- `deleted` - Marked for deletion
- `corrupted` - Corrupted files

**Valid order values:**
- `asc` - Ascending (oldest/smallest first)
- `desc` - Descending (newest/largest first)

**Response:**
```json
{
  "recordings": [
    {
      "id": 1,
      "camera_id": "test-camera-01",
      "camera_name": "Front Door Camera",
      "filename": "recording_20251216_100000.mp4",
      "file_path": "/recordings/camera-01/2025-12-16/recording_20251216_100000.mp4",
      "start_time": 1734343200,
      "end_time": 1734346800,
      "created_at": 1734343200,
      "duration_secs": 3600,
      "file_size_bytes": 2147483648,
      "codec": "h264",
      "resolution": "2560x1440",
      "fps": 30,
      "status": "active",
      "indexed_at": 1734343200
    }
  ],
  "total": 150,
  "page": 1,
  "per_page": 50,
  "total_pages": 3
}
```

**Status Codes:**
- `200 OK` - Success
- `400 Bad Request` - Invalid parameters
- `500 Internal Server Error` - Server error

**Examples:**

```bash
# List all recordings
curl "http://localhost:8080/api/v1/recordings"

# Filter by camera
curl "http://localhost:8080/api/v1/recordings?camera_id=test-camera-01"

# Filter by date range
curl "http://localhost:8080/api/v1/recordings?start_date=2025-12-16T00:00:00Z&end_date=2025-12-17T00:00:00Z"

# Filter by duration (1-2 hours)
curl "http://localhost:8080/api/v1/recordings?min_duration=3600&max_duration=7200"

# Pagination
curl "http://localhost:8080/api/v1/recordings?page=2&per_page=100"

# Sort by file size
curl "http://localhost:8080/api/v1/recordings?sort_by=file_size_bytes&order=desc"
```

---

#### `GET /api/v1/recordings/:id`

Get metadata for a specific recording.

**Path Parameters:**

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `id` | integer | Yes | Recording ID |

**Response:**
```json
{
  "id": 1,
  "camera_id": "test-camera-01",
  "camera_name": "Front Door Camera",
  "filename": "recording_20251216_100000.mp4",
  "file_path": "/recordings/camera-01/2025-12-16/recording_20251216_100000.mp4",
  "start_time": 1734343200,
  "end_time": 1734346800,
  "created_at": 1734343200,
  "duration_secs": 3600,
  "file_size_bytes": 2147483648,
  "codec": "h264",
  "resolution": "2560x1440",
  "fps": 30,
  "status": "active",
  "indexed_at": 1734343200
}
```

**Status Codes:**
- `200 OK` - Success
- `404 Not Found` - Recording not found
- `500 Internal Server Error` - Server error

**Example:**
```bash
curl "http://localhost:8080/api/v1/recordings/1"
```

---

#### `GET /api/v1/recordings/:id/stream`

Stream a recording video file with HTTP Range support for seeking.

**Path Parameters:**

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `id` | integer | Yes | Recording ID |

**Request Headers:**

| Header | Required | Description |
|--------|----------|-------------|
| `Range` | No | HTTP Range header for partial content (e.g., `bytes=0-1024`) |

**Response Headers:**

| Header | Description |
|--------|-------------|
| `Content-Type` | Video MIME type (e.g., `video/mp4`) |
| `Content-Length` | Full file size (200) or range size (206) |
| `Content-Range` | Range being returned (206 only) |
| `Accept-Ranges` | Always `bytes` |

**Status Codes:**
- `200 OK` - Full file stream
- `206 Partial Content` - Partial file stream (range request)
- `404 Not Found` - Recording not found or file missing
- `500 Internal Server Error` - Server error

**Examples:**

```bash
# Download full video
curl "http://localhost:8080/api/v1/recordings/1/stream" -o video.mp4

# Request specific byte range (for seeking)
curl "http://localhost:8080/api/v1/recordings/1/stream" \
  -H "Range: bytes=0-1048576" \
  -o partial.mp4

# Stream with video player (supports seeking)
vlc "http://localhost:8080/api/v1/recordings/1/stream"
```

---

### Exports

#### `POST /api/v1/exports`

Create a new video export job. Exports allow you to create custom clips from recordings with options for format conversion, resolution scaling, and speed adjustment.

**Request Body:**
```json
{
  "camera_id": "test-camera-01",
  "start_time": "2025-12-16T10:00:00Z",
  "end_time": "2025-12-16T11:00:00Z",
  "output_format": "mp4",
  "resolution": "1280x720",
  "speed_factor": 1.5
}
```

**Request Parameters:**

| Parameter | Type | Required | Default | Description |
|-----------|------|----------|---------|-------------|
| `camera_id` | string | Yes | - | Camera identifier |
| `start_time` | ISO 8601 | Yes | - | Export range start time |
| `end_time` | ISO 8601 | Conditional* | - | Export range end time |
| `duration_secs` | integer | Conditional* | - | Duration in seconds from start_time |
| `output_format` | string | No | `mp4` | Output format (see [Output Format Values](#output-format-values)) |
| `resolution` | string | No | original | Output resolution (see [Resolution Format](#resolution-format)) |
| `speed_factor` | float | No | `1.0` | Playback speed (see [Speed Factor Range](#speed-factor-range)) |

\* Either `end_time` OR `duration_secs` must be provided, but not both.

**Validation Rules:**
- Duration cannot exceed 24 hours (86400 seconds)
- `speed_factor` must be between 0.25 and 4.0
- `output_format` must be one of: `mp4`, `mkv`, `webm`
- `resolution` must be in format `WIDTHxHEIGHT` (e.g., `1920x1080`)
- `start_time` cannot be in the future

**Speed Factor Examples:**
- `0.25` - 4x slow motion
- `0.5` - 2x slow motion
- `1.0` - Normal speed (default)
- `2.0` - 2x speed (timelapse)
- `4.0` - 4x speed (fast timelapse)

**Response (201 Created):**
```json
{
  "job_id": "550e8400-e29b-41d4-a716-446655440000",
  "camera_id": "test-camera-01",
  "start_time": 1734343200,
  "end_time": 1734346800,
  "output_format": "mp4",
  "resolution": "1280x720",
  "speed_factor": 1.5,
  "status": "pending",
  "progress_percent": 0,
  "error_message": null,
  "created_at": 1734343200,
  "started_at": null,
  "completed_at": null,
  "expires_at": 1734429600,
  "download_url": null,
  "file_size_bytes": null
}
```

**Status Codes:**
- `201 Created` - Export job created successfully
- `400 Bad Request` - Invalid parameters or validation error
- `500 Internal Server Error` - Server error

**Examples:**

```bash
# Basic export (1 hour, normal speed)
curl -X POST "http://localhost:8080/api/v1/exports" \
  -H "Content-Type: application/json" \
  -d '{
    "camera_id": "test-camera-01",
    "start_time": "2025-12-16T10:00:00Z",
    "end_time": "2025-12-16T11:00:00Z"
  }'

# Export with duration (30 minutes)
curl -X POST "http://localhost:8080/api/v1/exports" \
  -H "Content-Type: application/json" \
  -d '{
    "camera_id": "test-camera-01",
    "start_time": "2025-12-16T10:00:00Z",
    "duration_secs": 1800
  }'

# Export with resolution downscaling
curl -X POST "http://localhost:8080/api/v1/exports" \
  -H "Content-Type: application/json" \
  -d '{
    "camera_id": "test-camera-01",
    "start_time": "2025-12-16T10:00:00Z",
    "end_time": "2025-12-16T11:00:00Z",
    "resolution": "1280x720"
  }'

# Timelapse export (2x speed)
curl -X POST "http://localhost:8080/api/v1/exports" \
  -H "Content-Type: application/json" \
  -d '{
    "camera_id": "test-camera-01",
    "start_time": "2025-12-16T00:00:00Z",
    "duration_secs": 86400,
    "speed_factor": 4.0,
    "output_format": "mp4"
  }'

# Slow motion export
curl -X POST "http://localhost:8080/api/v1/exports" \
  -H "Content-Type: application/json" \
  -d '{
    "camera_id": "test-camera-01",
    "start_time": "2025-12-16T10:00:00Z",
    "duration_secs": 60,
    "speed_factor": 0.25
  }'
```

---

#### `GET /api/v1/exports/:job_id`

Get the status and details of an export job.

**Path Parameters:**

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `job_id` | string | Yes | Export job UUID |

**Response:**
```json
{
  "job_id": "550e8400-e29b-41d4-a716-446655440000",
  "camera_id": "test-camera-01",
  "start_time": 1734343200,
  "end_time": 1734346800,
  "output_format": "mp4",
  "resolution": "1280x720",
  "speed_factor": 1.5,
  "status": "processing",
  "progress_percent": 45,
  "error_message": null,
  "created_at": 1734343200,
  "started_at": 1734343205,
  "completed_at": null,
  "expires_at": 1734429600,
  "download_url": null,
  "file_size_bytes": null
}
```

**Status Values:**
- `pending` - Job created, waiting in queue
- `queued` - Job added to worker queue
- `processing` - Currently being processed
- `completed` - Successfully completed, ready for download
- `failed` - Processing failed (see `error_message`)
- `cancelled` - Job was cancelled

**Status Codes:**
- `200 OK` - Success
- `404 Not Found` - Job not found
- `500 Internal Server Error` - Server error

**Example:**
```bash
curl "http://localhost:8080/api/v1/exports/550e8400-e29b-41d4-a716-446655440000"
```

---

#### `GET /api/v1/exports`

List export jobs with optional filtering and pagination.

**Query Parameters:**

| Parameter | Type | Required | Default | Description |
|-----------|------|----------|---------|-------------|
| `camera_id` | string | No | - | Filter by camera ID |
| `status` | string | No | - | Filter by status (see [Export Status Values](#export-status-values)) |
| `page` | integer | No | `1` | Page number |
| `per_page` | integer | No | `50` | Results per page (max: 1000) |

**Valid status values:**
- `pending` - Job created, waiting
- `queued` - Added to worker queue
- `processing` - Currently being processed
- `completed` - Ready for download
- `failed` - Processing failed
- `cancelled` - Job cancelled

**Response:**
```json
{
  "exports": [
    {
      "job_id": "550e8400-e29b-41d4-a716-446655440000",
      "camera_id": "test-camera-01",
      "start_time": 1734343200,
      "end_time": 1734346800,
      "output_format": "mp4",
      "resolution": "1280x720",
      "speed_factor": 1.5,
      "status": "completed",
      "progress_percent": 100,
      "error_message": null,
      "created_at": 1734343200,
      "started_at": 1734343205,
      "completed_at": 1734343800,
      "expires_at": 1734429600,
      "download_url": "/api/v1/exports/550e8400-e29b-41d4-a716-446655440000/download",
      "file_size_bytes": 1073741824
    }
  ],
  "total": 25,
  "page": 1,
  "per_page": 50,
  "total_pages": 1
}
```

**Status Codes:**
- `200 OK` - Success
- `400 Bad Request` - Invalid parameters
- `500 Internal Server Error` - Server error

**Examples:**

```bash
# List all exports
curl "http://localhost:8080/api/v1/exports"

# Filter by camera
curl "http://localhost:8080/api/v1/exports?camera_id=test-camera-01"

# Filter by status
curl "http://localhost:8080/api/v1/exports?status=completed"

# Pagination
curl "http://localhost:8080/api/v1/exports?page=2&per_page=20"
```

---

#### `GET /api/v1/exports/:job_id/download`

Download a completed export file.

**Path Parameters:**

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `job_id` | string | Yes | Export job UUID |

**Requirements:**
- Export job must have `status: "completed"`
- Output file must exist on disk
- Job must not be expired

**Request Headers:**

| Header | Required | Description |
|--------|----------|-------------|
| `Range` | No | HTTP Range header for partial content |

**Response Headers:**

| Header | Description |
|--------|-------------|
| `Content-Type` | Video MIME type based on output_format |
| `Content-Length` | File size or range size |
| `Content-Range` | Range being returned (206 only) |
| `Accept-Ranges` | Always `bytes` |

**Status Codes:**
- `200 OK` - Full file download
- `206 Partial Content` - Partial file download (range request)
- `400 Bad Request` - Export not completed or file missing
- `404 Not Found` - Job not found
- `500 Internal Server Error` - Server error

**Example:**
```bash
# Download completed export
curl "http://localhost:8080/api/v1/exports/550e8400-e29b-41d4-a716-446655440000/download" \
  -o export.mp4

# Stream with player
vlc "http://localhost:8080/api/v1/exports/550e8400-e29b-41d4-a716-446655440000/download"
```

---

#### `DELETE /api/v1/exports/:job_id`

Cancel a pending or in-progress export job.

**Path Parameters:**

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `job_id` | string | Yes | Export job UUID |

**Behavior:**
- If `status: "pending"` or `status: "queued"` - Job is immediately cancelled
- If `status: "processing"` - FFmpeg process is killed, job marked as cancelled
- If `status: "completed"` or `status: "failed"` - No action taken
- If `status: "cancelled"` - No action taken

**Response:**
```json
{
  "job_id": "550e8400-e29b-41d4-a716-446655440000",
  "camera_id": "test-camera-01",
  "start_time": 1734343200,
  "end_time": 1734346800,
  "output_format": "mp4",
  "resolution": "1280x720",
  "speed_factor": 1.5,
  "status": "cancelled",
  "progress_percent": 45,
  "error_message": null,
  "created_at": 1734343200,
  "started_at": 1734343205,
  "completed_at": 1734343300,
  "expires_at": 1734429600,
  "download_url": null,
  "file_size_bytes": null
}
```

**Status Codes:**
- `200 OK` - Job cancelled successfully
- `404 Not Found` - Job not found
- `500 Internal Server Error` - Server error

**Example:**
```bash
curl -X DELETE "http://localhost:8080/api/v1/exports/550e8400-e29b-41d4-a716-446655440000"
```

---

## Data Models

### Camera Configuration

Represents a camera configuration.

| Field | Type | Description |
|-------|------|-------------|
| `id` | string | Unique camera identifier |
| `name` | string | Human-readable camera name |
| `enabled` | boolean | Whether camera is enabled |
| `rtsp_url` | string | RTSP stream URL |
| `username` | string | RTSP authentication username |
| `password` | string | RTSP authentication password |
| `recording` | object | Recording settings (split method, codec, container) |
| `preview` | object | Preview/snapshot settings (interval, resolution, quality) |
| `retention` | object | Retention policy (optional: keep_hours, max_storage_mb, min_free_space_mb, max_disk_usage_percent; required: check_interval) |
| `reconnect` | object | Reconnection settings (max_attempts, delays, backoff) |

### Camera Status

Represents live camera status from the database.

| Field | Type | Description |
|-------|------|-------------|
| `camera_id` | string | Camera identifier |
| `camera_name` | string | Human-readable camera name |
| `enabled` | boolean | Whether camera is enabled |
| `recording_state` | string | Current state (stopped, recording, error, unknown) |
| `last_heartbeat` | integer \| null | Unix timestamp - last status update |
| `error_message` | string \| null | Error details if in error state |
| `updated_at` | integer | Unix timestamp - last status change |

### Camera with Status

Combines camera configuration with live status. Returned by camera endpoints.

| Field | Type | Description |
|-------|------|-------------|
| All fields from Camera Configuration | - | Full camera configuration |
| `status` | object \| null | Live camera status (null if not yet tracked) |

### Recording

Represents a recorded video file with metadata.

| Field | Type | Description |
|-------|------|-------------|
| `id` | integer | Unique recording identifier |
| `camera_id` | string | Camera identifier |
| `camera_name` | string | Human-readable camera name |
| `filename` | string | Original filename |
| `file_path` | string | Full filesystem path |
| `start_time` | integer | Unix timestamp - recording start |
| `end_time` | integer | Unix timestamp - recording end |
| `created_at` | integer | Unix timestamp - file creation |
| `duration_secs` | integer | Duration in seconds |
| `file_size_bytes` | integer | File size in bytes |
| `codec` | string | Video codec (h264, h265, etc.) |
| `resolution` | string | Video resolution (see [Resolution Format](#resolution-format)) |
| `fps` | integer | Frames per second |
| `status` | string | Recording status (see [Recording Status Values](#recording-status-values)) |
| `indexed_at` | integer | Unix timestamp - when added to database |

### Export Job

Represents a video export job request and its progress.

| Field | Type | Description |
|-------|------|-------------|
| `job_id` | string | UUID for job reference |
| `camera_id` | string | Camera identifier |
| `start_time` | integer | Unix timestamp - export range start |
| `end_time` | integer | Unix timestamp - export range end |
| `output_format` | string | Output format (see [Output Format Values](#output-format-values)) |
| `resolution` | string \| null | Output resolution (see [Resolution Format](#resolution-format)) |
| `speed_factor` | float | Playback speed (see [Speed Factor Range](#speed-factor-range)) |
| `status` | string | Job status (see [Export Status Values](#export-status-values)) |
| `progress_percent` | integer | Progress percentage (0-100) |
| `error_message` | string \| null | Error details if failed |
| `created_at` | integer | Unix timestamp - job creation |
| `started_at` | integer \| null | Unix timestamp - processing start |
| `completed_at` | integer \| null | Unix timestamp - completion time |
| `expires_at` | integer | Unix timestamp - TTL (created_at + 24h) |
| `download_url` | string \| null | Download path when completed |
| `file_size_bytes` | integer \| null | Output file size when completed |

**Note:** For detailed descriptions of status values, see [Export Status Values](#export-status-values) in the Parameter Reference section.

### Pagination Response

All list endpoints return this pagination structure.

| Field | Type | Description |
|-------|------|-------------|
| `total` | integer | Total number of matching results |
| `page` | integer | Current page number |
| `per_page` | integer | Results per page |
| `total_pages` | integer | Total number of pages |

---

## Configuration Details

### Retention Policy

The retention configuration supports multiple strategies for managing storage space. At least one retention method must be specified when retention is enabled.

#### Retention Methods

**Time-Based Retention** (optional):
- `keep_hours` (integer, optional): Delete recordings older than this many hours
- Example: `"keep_hours": 168` (keep last 7 days)

**Storage-Based Retention** (optional):
- `max_storage_mb` (integer, optional): Maximum storage per camera in GB
- `min_free_space_mb` (integer, optional): Keep at least this much free disk space in GB
- `max_disk_usage_percent` (integer 1-100, optional): Stop recording when disk usage exceeds this percentage

**Check Interval** (required):
- `check_interval` (string, required): How often to run retention checks (e.g., "1h", "30m")

#### Example Configurations

**Storage-based retention** (typical use case):
```json
{
  "retention": {
    "enabled": true,
    "max_storage_mb": 512000,
    "min_free_space_mb": 102400,
    "max_disk_usage_percent": 90,
    "check_interval": "1h"
  }
}
```

**Time-based retention** (backward compatible):
```json
{
  "retention": {
    "enabled": true,
    "keep_hours": 168,
    "check_interval": "1h"
  }
}
```

**Combined retention** (both time and storage limits):
```json
{
  "retention": {
    "enabled": true,
    "keep_hours": 720,
    "max_storage_mb": 1024000,
    "min_free_space_mb": 204800,
    "check_interval": "30m"
  }
}
```

#### Validation Rules

- When `enabled: true`, at least one retention method must be specified
- `max_disk_usage_percent` must be between 1 and 100
- `check_interval` must be a valid duration string (e.g., "1h", "30m", "5m")
- All storage values (max_storage_mb, min_free_space_mb) must be positive integers

---

## Error Handling

All errors follow a consistent JSON format:

```json
{
  "error": "Short error message",
  "details": "Detailed error description with context"
}
```

### HTTP Status Codes

| Code | Description | Common Causes |
|------|-------------|---------------|
| `200` | OK | Successful request |
| `201` | Created | Resource created successfully |
| `206` | Partial Content | Successful range request |
| `400` | Bad Request | Invalid parameters, validation errors |
| `404` | Not Found | Resource doesn't exist |
| `500` | Internal Server Error | Database error, file system error, server crash |

### Common Error Scenarios

**400 Bad Request Examples:**
```json
{
  "error": "Invalid time range",
  "details": "start_time must be before end_time"
}

{
  "error": "Duration too long",
  "details": "Export duration cannot exceed 24 hours (86400 seconds)"
}

{
  "error": "Invalid resolution",
  "details": "Resolution must be in format WIDTHxHEIGHT (e.g., 1920x1080)"
}

{
  "error": "Invalid speed_factor",
  "details": "speed_factor must be between 0.25 and 4.0"
}
```

**404 Not Found Examples:**
```json
{
  "error": "Recording not found",
  "details": "No recording found with id: 999"
}

{
  "error": "Export job not found",
  "details": "No export job found with job_id: invalid-uuid"
}
```

**500 Internal Server Error Examples:**
```json
{
  "error": "Database error",
  "details": "Failed to query recordings: database connection lost"
}

{
  "error": "File not found",
  "details": "Recording file does not exist at path: /recordings/..."
}
```

---

## Pagination

All list endpoints support pagination with consistent parameters.

### Query Parameters

| Parameter | Type | Default | Max | Description |
|-----------|------|---------|-----|-------------|
| `page` | integer | 1 | - | Page number (1-indexed) |
| `per_page` | integer | 50 | 1000 | Results per page |

### Response Format

```json
{
  "recordings": [...],  // or "exports"
  "total": 150,
  "page": 1,
  "per_page": 50,
  "total_pages": 3
}
```

### Example

```bash
# Get page 2 with 100 results
curl "http://localhost:8080/api/v1/recordings?page=2&per_page=100"

# Calculate available pages
# total_pages = ceil(total / per_page)
# Example: 150 total / 50 per_page = 3 pages
```

---

## Video Streaming

The API supports HTTP Range requests for efficient video streaming with seeking support.

### Features

- **HTTP Range Support**: Partial content delivery for video seeking
- **Automatic MIME Detection**: Correct Content-Type based on file extension
- **Streaming Optimized**: Content-Length headers for player compatibility
- **Seek Support**: Players can jump to any position in the video

### Headers

**Request:**
```
Range: bytes=0-1048576
Range: bytes=1048576-
Range: bytes=-1048576
```

**Response (206 Partial Content):**
```
HTTP/1.1 206 Partial Content
Content-Type: video/mp4
Content-Length: 1048577
Content-Range: bytes 0-1048576/2147483648
Accept-Ranges: bytes
```

**Response (200 OK - Full File):**
```
HTTP/1.1 200 OK
Content-Type: video/mp4
Content-Length: 2147483648
Accept-Ranges: bytes
```

### Supported Players

All major video players support HTTP Range requests:
- VLC Media Player
- MPV
- Web browsers (HTML5 video)
- Mobile players
- FFmpeg

### Examples

```bash
# Stream with VLC
vlc "http://localhost:8080/api/v1/recordings/1/stream"

# Download with curl (supports resume)
curl -C - "http://localhost:8080/api/v1/recordings/1/stream" -o video.mp4

# HTML5 video tag
<video controls>
  <source src="http://localhost:8080/api/v1/recordings/1/stream" type="video/mp4">
</video>

# FFmpeg processing
ffmpeg -i "http://localhost:8080/api/v1/recordings/1/stream" -c copy output.mp4
```

---

## Environment Configuration

Configure the API server using environment variables.

### Variables

| Variable | Type | Default | Description |
|----------|------|---------|-------------|
| `CONFIG_PATH` | string | `config.json` | Path to configuration file |
| `DATABASE_URL` | string | `sqlite://./sec-cam-api.db` | SQLite database connection URL |
| `HOST` | string | `0.0.0.0` | Server bind address |
| `PORT` | integer | `8080` | Server port |
| `RUST_LOG` | string | `info` | Logging level configuration |

### Examples

```bash
# Production configuration
CONFIG_PATH=/etc/sec-cam/config.json \
DATABASE_URL=sqlite:///var/lib/sec-cam/data.db \
HOST=0.0.0.0 \
PORT=8080 \
RUST_LOG=info,sec_cam_api=debug \
./sec-cam-api

# Development configuration
CONFIG_PATH=./config.json \
DATABASE_URL=sqlite://./dev.db \
HOST=127.0.0.1 \
PORT=3000 \
RUST_LOG=debug \
cargo run --bin sec-cam-api
```

### CORS Configuration

CORS is enabled for all origins (`*`). To restrict origins, modify the server configuration in:
```
crates/sec-cam-api/src/main.rs
```

---

## Database Schema

### Tables

#### `recordings`
Stores metadata for all recorded video files.

**Indexes:**
- `camera_id` - Fast filtering by camera
- `start_time` - Fast date range queries
- `(camera_id, start_time)` - Composite index for camera + time filtering
- `status` - Fast filtering by status

**Unique Constraints:**
- `file_path` - Prevent duplicate entries

#### `export_jobs`
Tracks all export job requests and their progress.

**Indexes:**
- `job_id` - Fast lookup by UUID
- `status` - Filter jobs by status
- `created_at` - Sort by creation time
- `expires_at` - Cleanup expired jobs
- `camera_id` - Filter by camera

**TTL:** Jobs expire 24 hours after creation (`expires_at = created_at + 24h`)

#### `camera_status`
Real-time status tracking for cameras (future feature).

**Primary Key:** `camera_id`

#### `stream_sessions`
Active HLS streaming sessions (future feature).

**Indexes:**
- `camera_id` - Filter by camera
- `last_access` - Cleanup stale sessions

---

## Export Processing

### Job Queue System

- **Worker Pool**: 3 concurrent workers (configurable)
- **Queue Type**: In-memory FIFO queue
- **Progress Tracking**: Real-time updates (0-100%)
- **Process Management**: FFmpeg process tracking for cancellation

### Processing Pipeline

1. **Job Creation** (`pending`)
   - Validate parameters
   - Insert into database
   - Return job_id to client

2. **Queue Addition** (`queued`)
   - Add to worker queue
   - Wait for available worker

3. **Processing** (`processing`)
   - Find matching recordings in time range
   - Spawn FFmpeg process with progress tracking
   - Update progress_percent in real-time
   - Track FFmpeg PID for cancellation

4. **Completion** (`completed` or `failed`)
   - Finalize output file
   - Set file_size_bytes
   - Generate download_url
   - Clean up temporary files

5. **Expiration**
   - Jobs expire 24 hours after creation
   - Cleanup worker removes expired jobs
   - Output files are deleted

### FFmpeg Export Command

```bash
ffmpeg -i concat_list.txt \
  -c:v libx264 \
  -preset fast \
  -crf 23 \
  -c:a aac \
  -vf "scale=1280:720,setpts=PTS/1.5" \
  -f mp4 \
  output.mp4
```

**Parameters:**
- `-vf scale` - Resolution scaling
- `setpts=PTS/speed_factor` - Speed adjustment
- `-c:v libx264` - H.264 encoding
- `-preset fast` - Encoding speed/quality balance
- `-crf 23` - Constant quality factor

---

## Future Features

Planned enhancements for future versions:

### Authentication & Authorization
- API key authentication
- User accounts and permissions
- Per-camera access control
- JWT token support

### Real-time Features
- WebSocket notifications for job progress
- Live streaming via HLS
- Real-time camera status updates

### Advanced Exports
- Multiple camera angles (split-screen)
- Audio mixing and volume control
- Subtitles and overlays
- Motion detection highlights

### Storage Management
- Automatic retention policies
- Cloud storage integration (S3, Azure, GCS)
- Backup and archival
- Deduplication

### Analytics
- Usage statistics
- Storage metrics
- Export job analytics
- Camera uptime tracking

---

## Support & Contributing

- **Documentation**: This file
- **Issues**: GitHub Issues
- **Source Code**: `/Users/vanrez/Documents/native_dev/sec-cam`

For questions or bug reports, please open an issue on the project repository.

---

## API Version History

### Version 1.1.0 (Current)
- **NEW:** Camera management endpoints (list, get, create, update, delete, enable, disable)
- **NEW:** Configuration management endpoints (get/update global, storage settings)
- **NEW:** Camera status integration with live database status
- **NEW:** Configuration file hot-reloading via API
- Recording management endpoints
- Video streaming with Range support
- Export job system with progress tracking
- Pagination and filtering
- SQLite database backend

### Version 1.0.0
- Initial release
- Recording management endpoints
- Video streaming with Range support
- Export job system with progress tracking
- Pagination and filtering
- SQLite database backend

---

**Last Updated:** 2025-12-17
**Generated By:** Claude Code (Sonnet 4.5)

**Documentation Version:** 1.2.0
- Added Camera management endpoints documentation
- Added Config management endpoints documentation
- Added CONFIG_PATH environment variable
- Updated examples with configuration file paths
- Added comprehensive Parameter Reference section
- Documented all enumerated parameter values
- Added Quick Reference Table for parameter lookup
- Added cross-references throughout documentation
