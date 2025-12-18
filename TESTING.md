# Testing Guide

This document describes the testing strategy and how to run tests for the sec-cam project.

## Test Organization

### API End-to-End Tests

Location: `crates/sec-cam-api/tests/api_e2e.rs`

Comprehensive integration tests that test the full API request/response cycle including:
- HTTP routing and request handling
- Database operations
- Configuration management
- JSON serialization/deserialization
- Error handling and validation

## Running Tests

### Quick Start

```bash
# Run all API tests
./scripts/test-api.sh

# Or run directly with cargo
cargo test --package sec-cam-api --test api_e2e
```

### Run Specific Tests

```bash
# Run specific test by name
cargo test --package sec-cam-api --test api_e2e test_cameras_list

# Run all camera tests
cargo test --package sec-cam-api --test api_e2e test_cameras

# Run with output
cargo test --package sec-cam-api --test api_e2e -- --nocapture
```

### Run Tests Sequentially

Some tests may conflict if run in parallel. Use `--test-threads=1`:

```bash
cargo test --package sec-cam-api --test api_e2e -- --test-threads=1
```

## Test Coverage

### Cameras API (`/cameras`)
- ✅ `test_cameras_list` - List all cameras
- ✅ `test_cameras_get_by_id` - Get specific camera
- ✅ `test_cameras_get_not_found` - 404 for invalid ID
- ✅ `test_cameras_create` - Create new camera
- ✅ `test_cameras_create_duplicate_id` - Prevent duplicate IDs
- ✅ `test_cameras_update` - Update camera settings
- ✅ `test_cameras_delete` - Delete camera
- ✅ `test_cameras_enable` - Enable camera
- ✅ `test_cameras_disable` - Disable camera
- ✅ `test_camera_validation_empty_id` - Validate empty ID
- ✅ `test_camera_validation_invalid_resolution` - Validate resolution format

### Configuration API (`/config`)
- ✅ `test_config_get_full` - Get complete configuration
- ✅ `test_config_get_global` - Get global settings
- ✅ `test_config_update_global` - Update global settings
- ✅ `test_config_get_storage` - Get storage settings
- ✅ `test_config_update_storage` - Update storage settings

### Recordings API (`/recordings`)
- ✅ `test_recordings_list_empty` - List recordings (empty)

### Exports API (`/exports`)
- ✅ `test_exports_list_empty` - List exports (empty)
- ✅ `test_exports_create` - Create export job
- ✅ `test_exports_create_invalid_duration` - Validate duration limits
- ✅ `test_exports_create_invalid_speed_factor` - Validate speed factor range

### Health Check
- ✅ `test_health_check` - API health endpoint

**Total: 22 tests**

## Test Architecture

### Test Setup

Each test creates a fresh environment with:
1. **Temporary directory** for database and config files
2. **In-memory SQLite database** initialized with schema
3. **Test configuration** with one pre-configured camera
4. **Worker pool** for export processing (1 worker for tests)
5. **Axum router** with all API endpoints configured

### Test Helpers

#### `create_test_app()`
Creates a complete test environment with fresh database, config, and router.

**Returns:**
- `Router` - Configured Axum application
- `TempDir` - Temporary directory (auto-cleaned on drop)
- `Arc<RwLock<AppConfig>>` - Shared configuration

#### `request_json()`
Makes HTTP requests to the test app and returns JSON responses.

**Parameters:**
- `app` - Mutable router reference
- `method` - HTTP method (GET, POST, PUT, DELETE)
- `uri` - Request path
- `body` - Optional JSON request body

**Returns:**
- `(StatusCode, Value)` - HTTP status and JSON response

### Test Isolation

- Each test gets a **fresh database** in a temporary directory
- Tests use **temporary config files** that are auto-deleted
- Tests can run **in parallel** (use `--test-threads=1` if needed)
- No shared state between tests

## Adding New Tests

### Template for API Endpoint Test

```rust
#[tokio::test]
async fn test_your_endpoint() {
    let (mut app, _temp_dir, _config) = create_test_app().await;

    let request_body = json!({
        "field": "value"
    });

    let (status, json) = request_json(
        &mut app,
        "POST",
        "/your/endpoint",
        Some(request_body)
    ).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["field"], "expected_value");
}
```

### Testing Error Cases

```rust
#[tokio::test]
async fn test_validation_error() {
    let (mut app, _temp_dir, _config) = create_test_app().await;

    let invalid_data = json!({
        "field": "invalid"
    });

    let (status, json) = request_json(
        &mut app,
        "POST",
        "/endpoint",
        Some(invalid_data)
    ).await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(json["error"].as_str().unwrap().contains("validation"));
}
```

## Continuous Integration

The test suite is designed to run in CI environments:

```yaml
# Example GitHub Actions
- name: Run API Tests
  run: ./scripts/test-api.sh
```

## Test Database

Tests use SQLite in-memory databases that are:
- Created fresh for each test
- Automatically cleaned up after tests
- Isolated from production data
- Fast (no disk I/O)

The database URL format: `sqlite://<temp_dir>/test.db`

## Troubleshooting

### Tests Fail with "Read-only file system"

The config file path must be relative, not absolute. Check that paths don't start with `/`.

### Tests Timeout

Export tests may take longer due to FFmpeg processing. Increase timeout:

```bash
cargo test --package sec-cam-api --test api_e2e -- --test-threads=1 --timeout=300
```

### Database Lock Errors

Run tests sequentially to avoid database conflicts:

```bash
cargo test --package sec-cam-api --test api_e2e -- --test-threads=1
```

### Port Conflicts

Tests use in-process routing (no real HTTP server), so there are no port conflicts.

## Best Practices

1. **Test one thing per test** - Each test should verify a single behavior
2. **Use descriptive names** - `test_cameras_create_duplicate_id` vs `test_create_camera_2`
3. **Clean up resources** - Use `TempDir` for automatic cleanup
4. **Test error cases** - Don't just test the happy path
5. **Keep tests fast** - Use minimal data and avoid unnecessary delays
6. **Make tests deterministic** - Avoid time-dependent or random data

## Future Test Coverage

Planned additions:
- [ ] Video streaming tests (range requests)
- [ ] Export job processing tests
- [ ] Database migration tests
- [ ] Performance/load tests
- [ ] WebSocket/SSE tests for real-time updates

---

**Last Updated:** 2025-12-17
**Test Framework:** Tokio Test + Axum Tower Testing
**Total Test Coverage:** 22 integration tests
