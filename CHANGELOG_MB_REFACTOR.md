# Storage Units Refactor: GB → MB

**Date**: December 18, 2025
**Version**: Config Schema v2.0

## Summary

Refactored retention configuration to use **megabytes (MB)** instead of **gigabytes (GB)** for storage limits. This provides better granularity and is more conventional for storage configuration.

## Changes

### Schema Changes

**File**: `crates/sec-cam-common/src/config/schema.rs`

#### Renamed Fields

| Old Field Name | New Field Name | Units | Type |
|----------------|----------------|-------|------|
| `max_storage_gb` | `max_storage_mb` | Megabytes | `Option<u64>` |
| `min_free_space_gb` | `min_free_space_mb` | Megabytes | `Option<u64>` |

#### Updated Types

```rust
// OLD (GB)
pub struct RetentionConfig {
    pub max_storage_gb: Option<u64>,       // GB
    pub min_free_space_gb: Option<u64>,    // GB
    ...
}

// NEW (MB)
pub struct RetentionConfig {
    pub max_storage_mb: Option<u64>,       // MB
    pub min_free_space_mb: Option<u64>,    // MB
    ...
}
```

### Configuration Files Updated

#### `config.json`

```diff
  "retention": {
    "enabled": true,
-   "max_storage_gb": 1,
-   "min_free_space_gb": 50,
+   "max_storage_mb": 1024,
+   "min_free_space_mb": 51200,
    "max_disk_usage_percent": 85,
    "check_interval": "5m"
  }
```

**Conversion**:
- 1 GB = 1,024 MB
- 50 GB = 51,200 MB

#### `config.example.json`

```diff
  "retention": {
    "enabled": true,
-   "max_storage_gb": 500,
-   "min_free_space_gb": 100,
+   "max_storage_mb": 512000,
+   "min_free_space_mb": 102400,
    "max_disk_usage_percent": 90,
    "check_interval": "1h"
  }
```

**Conversion**:
- 500 GB = 512,000 MB
- 100 GB = 102,400 MB

### Code Updates

#### Test Files

**File**: `crates/sec-cam-api/tests/api_e2e.rs`

```diff
  retention: RetentionConfig {
      enabled: true,
      keep_hours: Some(168),
-     max_storage_gb: None,
-     min_free_space_gb: None,
+     max_storage_mb: None,
+     min_free_space_mb: None,
      max_disk_usage_percent: None,
      check_interval: "1h".to_string(),
  },
```

#### Documentation

**File**: `API.md`

Updated all references to use MB:
- Parameter descriptions
- Example requests/responses
- Validation rules
- Quick reference tables

## Conversion Reference

For migrating existing configurations:

| GB Value | MB Value | Example Use Case |
|----------|----------|------------------|
| 1 GB | 1,024 MB | Small test camera |
| 10 GB | 10,240 MB | Single camera, 1 day |
| 50 GB | 51,200 MB | Single camera, 1 week |
| 100 GB | 102,400 MB | Multiple cameras, backup |
| 500 GB | 512,000 MB | Production deployment |
| 1 TB | 1,024,000 MB | Large installation |

### Formula

```
MB = GB × 1,024
GB = MB ÷ 1,024
```

## Migration Guide

### For Users

1. **Update config.json**:
   ```bash
   # Before
   "max_storage_gb": 500,
   "min_free_space_gb": 100

   # After (multiply by 1024)
   "max_storage_mb": 512000,
   "min_free_space_mb": 102400
   ```

2. **Validate config**:
   ```bash
   cargo run -p sec-cam-api help
   # Should load without errors
   ```

3. **Test**:
   ```bash
   cargo test -p sec-cam-common --lib config
   cargo test -p sec-cam-api --test api_e2e
   ```

### For Developers

If you have custom code referencing these fields:

```rust
// OLD
let max_storage_bytes = config.retention.max_storage_gb
    .map(|gb| gb * 1_000_000_000);

// NEW
let max_storage_bytes = config.retention.max_storage_mb
    .map(|mb| mb * 1_000_000);
```

## Breaking Changes

⚠️ **This is a breaking change** for existing configurations:

1. **Field names changed**: Code using `max_storage_gb` or `min_free_space_gb` will not compile
2. **Values need conversion**: Old GB values must be multiplied by 1,024

## Backward Compatibility

**Not provided**. This is a clean break to avoid confusion.

If you need to support both:
```rust
#[serde(default)]
pub max_storage_mb: Option<u64>,

#[serde(default, alias = "max_storage_gb")]
pub max_storage_mb_legacy: Option<u64>,

// Then in code:
let max_storage_mb = self.max_storage_mb
    .or_else(|| self.max_storage_mb_legacy.map(|gb| gb * 1024));
```

## Benefits

### 1. **Better Granularity**
```json
// Before: Can't specify 1.5 GB
"max_storage_gb": 1   // Too small
"max_storage_gb": 2   // Too large

// After: Exact value
"max_storage_mb": 1536  // Exactly 1.5 GB
```

### 2. **Industry Standard**
Most storage systems and cloud providers use MB as the primary unit for configuration.

### 3. **Easier Math**
```
// Calculate remaining space
let remaining_mb = max_storage_mb - used_mb;

// vs GB (requires float math or larger units)
let remaining_gb = max_storage_gb - (used_bytes / 1_000_000_000);
```

### 4. **Consistent with Other Config**
```json
{
  "split_value": "100MB",     // Already using MB
  "max_storage_mb": 512000,   // Now consistent!
}
```

## Validation

All existing tests pass:
```bash
✓ cargo test -p sec-cam-common --lib config
✓ cargo test -p sec-cam-api --test api_e2e
✓ cargo build -p sec-cam-api
✓ cargo build -p sec-cam-recorder
```

## Files Changed

```
Modified:
  ✓ crates/sec-cam-common/src/config/schema.rs
  ✓ crates/sec-cam-api/tests/api_e2e.rs
  ✓ config.json
  ✓ config.example.json
  ✓ API.md

Added:
  ✓ CHANGELOG_MB_REFACTOR.md (this file)
```

## Next Steps

1. ✅ Update all configurations in production
2. ✅ Rebuild and redeploy services
3. ✅ Update any monitoring dashboards to show MB
4. ✅ Update user documentation

## Questions?

See:
- **Config Schema**: `crates/sec-cam-common/src/config/schema.rs`
- **API Docs**: `API.md` (search for "retention")
- **Examples**: `config.example.json`
