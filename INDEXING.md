# Recording Indexing System

This document explains how recordings are indexed into the database for the sec-cam API.

## Overview

The indexing system ensures that video recordings are immediately available through the REST API without manual intervention. When the recorder creates a new video file, it is automatically indexed into the shared SQLite database within **2-3 seconds**.

## Architecture

```
┌─────────────────┐         ┌─────────────────┐
│                 │         │                 │
│  sec-cam-       │         │  sec-cam-api    │
│  recorder       │         │                 │
│                 │         │                 │
│  ┌───────────┐  │         │  ┌───────────┐  │
│  │  FFmpeg   │──┼─creates─┼─▶│  REST API │  │
│  │  Segment  │  │ .mp4    │  │           │  │
│  └───────────┘  │         │  └─────┬─────┘  │
│        │        │         │        │        │
│        ▼        │         │        ▼        │
│  ┌───────────┐  │ shared  │  ┌───────────┐  │
│  │ Auto-     │  │ volume  │  │  SQLite   │  │
│  │ Indexer   │◀─┼─────────┼─▶│  Database │  │
│  │ (inotify) │  │         │  │           │  │
│  └───────────┘  │         │  └───────────┘  │
│                 │         │                 │
└─────────────────┘         └─────────────────┘
```

## How It Works

### 1. **Recorder Creates Video Files**
- FFmpeg's segment muxer creates MP4 files automatically
- Files are written to: `recordings/{camera_name}/{date}/{filename}.mp4`
- Example: `recordings/Test_Camera/2025-12-18/Test_Camera_20251218_030002_20251217_210004_3d.mp4`

### 2. **File System Watcher Detects New Files**
- The auto-indexer uses `notify` crate (inotify on Linux, FSEvents on macOS)
- Watches the recordings directory recursively
- Triggers on `CREATE` and `MODIFY` events for `.mp4` files

### 3. **Verification Before Indexing**
- Waits 2 seconds after detection
- Checks file is no longer being written (size stable)
- Ensures file size > 0 bytes

### 4. **Metadata Extraction**
- **From filesystem**: file size, creation time
- **From filename**: camera name, start/end timestamps
- **From FFprobe**: duration, codec, resolution, FPS

### 5. **Database Insertion**
- Inserts record into `recordings` table
- Marks status as `active`
- Records indexed timestamp

### 6. **Immediate Availability**
- Recording appears in API `/api/v1/recordings` within 2-3 seconds
- Can be used for exports, searches, and downloads immediately

## Database Schema

The auto-indexer writes to the same `recordings` table used by the API:

```sql
CREATE TABLE recordings (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    camera_id TEXT NOT NULL,
    camera_name TEXT NOT NULL,
    filename TEXT NOT NULL,
    file_path TEXT NOT NULL UNIQUE,
    start_time DATETIME NOT NULL,
    end_time DATETIME,
    created_at DATETIME NOT NULL,
    duration_secs INTEGER,
    file_size_bytes INTEGER NOT NULL,
    codec TEXT,
    resolution TEXT,
    fps INTEGER,
    status TEXT NOT NULL,
    indexed_at DATETIME NOT NULL
);
```

## Configuration

### Environment Variables

**Recorder:**
```bash
DATABASE_URL=sqlite:///app/data/sec-cam-api.db
```

**API:**
```bash
DATABASE_URL=sqlite:///app/data/sec-cam-api.db
```

Both services **must** point to the same database file.

### Docker Setup

The `docker-compose.yml` shares the database via a named volume:

```yaml
volumes:
  api-data:  # Shared volume for database

services:
  recorder:
    environment:
      - DATABASE_URL=sqlite:///app/data/sec-cam-api.db
    volumes:
      - api-data:/app/data  # Mount shared database

  api:
    environment:
      - DATABASE_URL=sqlite:///app/data/sec-cam-api.db
    volumes:
      - api-data:/app/data  # Mount shared database
```

### Feature Flags

Auto-indexing is enabled by default via the `auto-index` feature:

```toml
[features]
default = ["auto-index"]
auto-index = ["sqlx", "notify"]
```

To disable auto-indexing:
```bash
cargo build --no-default-features
```

## Monitoring

### Logs

The auto-indexer emits structured logs:

```
INFO auto-indexer: Starting recording auto-indexer path=./recordings
INFO auto-indexer: File system watcher initialized
INFO auto-indexer: ✓ Indexed recording immediately path=Test_Camera_...mp4
```

### Verification

Check that recordings are being indexed:

```bash
# Count total recordings
sqlite3 sec-cam-api.db "SELECT COUNT(*) FROM recordings;"

# Show recently indexed
sqlite3 sec-cam-api.db "
  SELECT camera_name, filename, indexed_at
  FROM recordings
  ORDER BY indexed_at DESC
  LIMIT 5;
"

# Check indexing latency (time between file creation and indexing)
sqlite3 sec-cam-api.db "
  SELECT
    filename,
    CAST((julianday(indexed_at) - julianday(created_at)) * 86400 AS INTEGER) as latency_seconds
  FROM recordings
  WHERE status = 'active'
  ORDER BY indexed_at DESC
  LIMIT 10;
"
```

## Manual Indexing

If auto-indexing is disabled or fails, you can manually index recordings:

### Using the Indexer Binary

```bash
# Build indexer
cargo build --bin indexer --release

# Run indexer
./target/release/indexer /path/to/recordings

# With custom database
DATABASE_URL=sqlite:///custom/path/db.sqlite ./target/release/indexer
```

### Docker

```bash
docker exec sec-cam-api /app/indexer /app/recordings
```

## Performance

### Indexing Speed
- **Detection**: < 1 second (inotify/FSEvents)
- **Verification**: 2 seconds (wait for file stability)
- **Metadata extraction**: 0.5-1 second (FFprobe)
- **Database write**: < 100ms
- **Total latency**: 2-3 seconds from file creation

### Resource Usage
- CPU: < 1% (idle, event-driven)
- Memory: ~5MB (file watcher + small buffer)
- Database connections: 2 per recorder instance

## Troubleshooting

### Recordings Not Appearing in API

1. **Check database connection:**
   ```bash
   docker logs sec-cam-recorder | grep -i "database\|indexer"
   ```

2. **Verify shared volume:**
   ```bash
   docker exec sec-cam-recorder ls -la /app/data/
   docker exec sec-cam-api ls -la /app/data/
   ```
   Both should show `sec-cam-api.db`

3. **Check file watcher:**
   ```bash
   docker logs sec-cam-recorder | grep -i "watcher"
   ```
   Should show: "File system watcher initialized"

4. **Test manual indexing:**
   ```bash
   docker exec sec-cam-api /app/indexer /app/recordings
   ```

### Indexing Failures

Common causes:
- **FFprobe not available**: Install ffmpeg in container
- **Permission issues**: Check file/directory permissions
- **Database locked**: Reduce connection pool size
- **Invalid filenames**: Ensure filenames follow pattern

View errors:
```bash
docker logs sec-cam-recorder | grep -i error
```

## Best Practices

1. **Use shared volume for database** - Never use separate databases for recorder and API

2. **Monitor indexing latency** - Alert if latency > 10 seconds

3. **Regular health checks** - Verify new recordings appear in API

4. **Database backups** - Backup the SQLite database regularly

5. **Log retention** - Keep logs for debugging indexing issues

## Alternative Approaches

### Why Not These?

1. **HTTP Webhook** - Adds network dependency, requires retry logic, slower
2. **Message Queue (Redis/NATS)** - Additional infrastructure, overkill for single-host
3. **Periodic Scanning** - Not immediate (30-60s delay), inefficient
4. **FFmpeg List File** - Requires parsing, no concurrency handling

### Current Solution Benefits

- ✅ **Immediate** (2-3s latency)
- ✅ **No message loss** (transactional database writes)
- ✅ **No external dependencies** (just SQLite)
- ✅ **Lightweight** (event-driven, not polling)
- ✅ **Simple** (one shared database)
- ✅ **Reliable** (survives crashes, no queue)
