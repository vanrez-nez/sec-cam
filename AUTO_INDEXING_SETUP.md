# Auto-Indexing Quick Setup Guide

## What Is This?

The recorder now **automatically indexes recordings** into the database as soon as FFmpeg creates them. No manual indexing needed!

## ⚡ Quick Start

### Docker (Recommended)

1. **Ensure database is shared** (already configured in `docker-compose.yml`):
   ```yaml
   volumes:
     api-data:  # Shared database volume

   services:
     recorder:
       environment:
         - DATABASE_URL=sqlite:///app/data/sec-cam-api.db
       volumes:
         - api-data:/app/data

     api:
       environment:
         - DATABASE_URL=sqlite:///app/data/sec-cam-api.db
       volumes:
         - api-data:/app/data
   ```

2. **Rebuild containers** with auto-indexing:
   ```bash
   docker-compose down
   docker-compose build
   docker-compose up -d
   ```

3. **Verify auto-indexing started**:
   ```bash
   docker logs sec-cam-recorder | grep indexer
   ```

   Should show:
   ```
   INFO Starting recording auto-indexer path=/app/recordings
   INFO Auto-indexer started - recordings will be indexed immediately
   INFO File system watcher initialized
   ```

4. **Test it** - Wait for a new recording, then:
   ```bash
   curl http://localhost:4040/api/v1/recordings | jq '.recordings | length'
   ```

### Local Development

1. **Set database URL**:
   ```bash
   export DATABASE_URL=sqlite://./sec-cam-api.db
   ```

2. **Build with auto-index feature**:
   ```bash
   cargo build --features auto-index
   ```

3. **Run recorder**:
   ```bash
   DATABASE_URL=sqlite://./sec-cam-api.db ./target/debug/sec-cam-recorder
   ```

4. **Run API** (in another terminal):
   ```bash
   DATABASE_URL=sqlite://./sec-cam-api.db ./target/debug/sec-cam-api
   ```

## ✅ Verification

### Check Indexing is Working

```bash
# Watch logs for indexing events
docker logs -f sec-cam-recorder | grep "Indexed recording"

# Should see:
# INFO ✓ Indexed recording immediately path=Test_Camera_...mp4
```

### Query Recent Recordings

```bash
sqlite3 /path/to/sec-cam-api.db "
  SELECT
    camera_name,
    filename,
    duration_secs,
    datetime(indexed_at) as indexed
  FROM recordings
  ORDER BY indexed_at DESC
  LIMIT 5;
"
```

### Test via API

```bash
# List recordings
curl http://localhost:4040/api/v1/recordings | jq

# Should return recordings created within last few seconds
```

## 🎯 How It Works

```
FFmpeg creates video ──▶ inotify detects file ──▶ Wait 2s (stabilize)
                                                          │
                                                          ▼
API queries database ◀── SQLite INSERT ◀── Extract metadata
```

**Timeline:**
- `T+0s`: FFmpeg creates video file
- `T+1s`: File watcher detects new file
- `T+3s`: File verified complete, metadata extracted
- `T+3s`: Inserted into database
- `T+3s`: **Available in API** ✅

## 🔧 Configuration

### Enable/Disable Auto-Indexing

**Enabled by default**. To disable:

```toml
# Cargo.toml
[features]
default = []  # Remove "auto-index"
```

Or build without default features:
```bash
cargo build --no-default-features
```

### Database Location

```bash
# Default
DATABASE_URL=sqlite://./sec-cam-api.db

# Custom path
DATABASE_URL=sqlite:///var/lib/sec-cam/database.db

# In-memory (testing only, data lost on restart)
DATABASE_URL=sqlite::memory:
```

### Recordings Directory

Set in `config.json`:
```json
{
  "storage": {
    "base_directory": "./recordings"
  }
}
```

## 🐛 Troubleshooting

### "No recordings appear in API"

**Check 1**: Database is shared
```bash
docker exec sec-cam-recorder ls -la /app/data/
docker exec sec-cam-api ls -la /app/data/
# Both should show sec-cam-api.db
```

**Check 2**: Auto-indexer is running
```bash
docker logs sec-cam-recorder | grep "Auto-indexer started"
```

**Check 3**: Manual indexing works
```bash
docker exec sec-cam-api /app/indexer /app/recordings
curl http://localhost:4040/api/v1/recordings | jq '.total'
```

### "Failed to connect to database"

**Cause**: Database file doesn't exist or wrong permissions

**Fix**: API service must start first to create database
```bash
docker-compose up -d api  # Start API first
sleep 5
docker-compose up -d recorder  # Then recorder
```

### "File watcher error"

**Cause**: inotify limit reached (Linux only)

**Fix**: Increase inotify watches
```bash
echo fs.inotify.max_user_watches=524288 | sudo tee -a /etc/sysctl.conf
sudo sysctl -p
```

## 📊 Performance

- **Latency**: 2-3 seconds from file creation to API availability
- **CPU**: < 1% (event-driven, not polling)
- **Memory**: ~5MB overhead
- **Database**: 2 connections per recorder

## 🎓 Advanced

### Custom Indexing Logic

See `crates/sec-cam-recorder/src/indexer/watcher.rs`:

```rust
async fn index_recording(pool: &SqlitePool, path: &Path) -> anyhow::Result<()> {
    // Add custom logic here
    // - Skip certain files
    // - Add custom metadata
    // - Send notifications
}
```

### Monitoring Indexing Latency

```sql
SELECT
  AVG(CAST((julianday(indexed_at) - julianday(created_at)) * 86400 AS INTEGER)) as avg_latency_seconds
FROM recordings
WHERE indexed_at > datetime('now', '-1 hour');
```

### Disable for Specific Cameras

Currently not supported. Workaround: Use separate database for cameras that shouldn't be indexed.

## 📚 Further Reading

- **Full Documentation**: See `INDEXING.md`
- **API Reference**: See `API.md`
- **Database Schema**: `crates/sec-cam-api/migrations/001_initial.sql`
- **Watcher Implementation**: `crates/sec-cam-recorder/src/indexer/watcher.rs`
