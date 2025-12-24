use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use parking_lot::RwLock;
use serde_json::{json, Value};
use std::sync::Arc;
use tempfile::TempDir;
use tower::ServiceExt;

use sec_cam_api::{api, auth::JwtSecret, db};
use sec_cam_common::config::schema::{
    AppConfig, CameraConfig, GlobalConfig, MediaMtxConfig, PreviewConfig, RecordingConfig,
    ReconnectConfig, RetentionConfig, ServerConfig, StorageConfig,
};

/// Test helper to create a test app with fresh database and config
async fn create_test_app() -> (axum::Router, TempDir, Arc<RwLock<AppConfig>>) {
    // Create temporary directory for database and config
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");
    let config_path = temp_dir.path().join("config.json");

    // Initialize test database
    let database_url = format!("sqlite://{}", db_path.display());
    let pool = db::init_database(&database_url).await.unwrap();

    // Create test configuration
    let test_config = AppConfig {
        global: GlobalConfig {
            log_level: "debug".to_string(),
            log_directory: "./logs".to_string(),
            max_log_files: 7,
            health_check_interval_secs: 30,
            max_restart_attempts: 5,
            restart_backoff_secs: vec![5, 10, 30],
            camera_probe_interval_secs: 30,
            camera_probe_timeout_secs: 5,
        },
        server: ServerConfig {
            host: "0.0.0.0".to_string(),
            port: 8080,
        },
        storage: StorageConfig {
            base_directory: "./recordings".to_string(),
            directory_structure: "{camera_name}/{date}".to_string(),
            filename_pattern: "{camera_name}_{timestamp}.mp4".to_string(),
        },
        mediamtx: MediaMtxConfig {
            enabled: false,
            host: "localhost".to_string(),
            rtsp_port: 8554,
            webrtc_port: 8889,
            api_port: 9997,
        },
        cameras: vec![
            CameraConfig {
                id: "test-camera-01".to_string(),
                name: "Test Camera 1".to_string(),
                enabled: true,
                rtsp_url: "rtsp://192.168.1.100:554/stream1".to_string(),
                username: "admin".to_string(),
                password: "password".to_string(),
                recording: RecordingConfig {
                    enabled: true,
                    split_method: "time".to_string(),
                    split_value: "1h".to_string(),
                    codec: "copy".to_string(),
                    container: "mp4".to_string(),
                },
                preview: PreviewConfig {
                    enabled: true,
                    mode: "static".to_string(),
                    interval: "5m".to_string(),
                    resolution: "1280x720".to_string(),
                    quality: 85,
                },
                retention: RetentionConfig {
                    enabled: true,
                    keep_hours: Some(168),
                    max_storage_mb: None,
                    min_free_space_mb: None,
                    max_disk_usage_percent: None,
                    check_interval: "1h".to_string(),
                },
                reconnect: ReconnectConfig {
                    max_attempts: 10,
                    initial_delay_secs: 5,
                    max_delay_secs: 300,
                    backoff_multiplier: 2.0,
                },
            },
        ],
    };

    let config = Arc::new(RwLock::new(test_config.clone()));

    // Write initial config to file so persist operations work
    std::fs::write(
        &config_path,
        serde_json::to_string_pretty(&test_config).unwrap(),
    )
    .unwrap();

    // Initialize worker pool for exports
    let worker_pool = sec_cam_api::exports::start_worker_pool(pool.clone(), 1).await;

    // Create test JWT secret
    let jwt_secret = Arc::new(JwtSecret::from_secret(b"test_secret_key_32_bytes_long!!"));

    // Create router (no MediaMTX for tests)
    let app = api::create_router(
        pool,
        worker_pool,
        config.clone(),
        config_path,
        jwt_secret,
        None,
    );

    (app, temp_dir, config)
}

/// Helper to make a request and get JSON response
async fn request_json(
    app: &mut axum::Router,
    method: &str,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut req_builder = Request::builder().uri(uri).method(method);

    let body = if let Some(json_body) = body {
        req_builder = req_builder.header("content-type", "application/json");
        Body::from(serde_json::to_vec(&json_body).unwrap())
    } else {
        Body::empty()
    };

    let request = req_builder.body(body).unwrap();

    let response = app.clone().oneshot(request).await.unwrap();

    let status = response.status();
    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body).unwrap_or(json!({}));

    (status, json)
}

#[tokio::test]
async fn test_health_check() {
    let (mut app, _temp_dir, _config) = create_test_app().await;

    let request = Request::builder()
        .uri("/health")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_cameras_list() {
    let (mut app, _temp_dir, _config) = create_test_app().await;

    let (status, json) = request_json(&mut app, "GET", "/cameras", None).await;

    assert_eq!(status, StatusCode::OK);
    assert!(json.is_array());
    let cameras = json.as_array().unwrap();
    assert_eq!(cameras.len(), 1);
    assert_eq!(cameras[0]["id"], "test-camera-01");
    assert_eq!(cameras[0]["name"], "Test Camera 1");
    assert_eq!(cameras[0]["enabled"], true);
}

#[tokio::test]
async fn test_cameras_get_by_id() {
    let (mut app, _temp_dir, _config) = create_test_app().await;

    let (status, json) = request_json(&mut app, "GET", "/cameras/test-camera-01", None).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["id"], "test-camera-01");
    assert_eq!(json["name"], "Test Camera 1");
    assert_eq!(json["rtsp_url"], "rtsp://192.168.1.100:554/stream1");
}

#[tokio::test]
async fn test_cameras_get_not_found() {
    let (mut app, _temp_dir, _config) = create_test_app().await;

    let (status, json) = request_json(&mut app, "GET", "/cameras/nonexistent", None).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(json["error"].as_str().unwrap().contains("not found"));
}

#[tokio::test]
async fn test_cameras_create() {
    let (mut app, _temp_dir, _config) = create_test_app().await;

    let new_camera = json!({
        "id": "test-camera-02",
        "name": "Test Camera 2",
        "enabled": true,
        "rtsp_url": "rtsp://192.168.1.101:554/stream1",
        "username": "admin",
        "password": "password",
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
    });

    let (status, json) = request_json(&mut app, "POST", "/cameras", Some(new_camera)).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["id"], "test-camera-02");
    assert_eq!(json["name"], "Test Camera 2");

    // Verify it was added to the list
    let (status, json) = request_json(&mut app, "GET", "/cameras", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json.as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn test_cameras_create_duplicate_id() {
    let (mut app, _temp_dir, _config) = create_test_app().await;

    let duplicate_camera = json!({
        "id": "test-camera-01",
        "name": "Duplicate Camera",
        "enabled": true,
        "rtsp_url": "rtsp://192.168.1.102:554/stream1",
        "username": "admin",
        "password": "password",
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
    });

    let (status, json) = request_json(&mut app, "POST", "/cameras", Some(duplicate_camera)).await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(json["error"].as_str().unwrap().contains("already exists"));
}

#[tokio::test]
async fn test_cameras_update() {
    let (mut app, _temp_dir, _config) = create_test_app().await;

    let update_data = json!({
        "name": "Updated Camera Name",
        "enabled": false
    });

    let (status, json) = request_json(
        &mut app,
        "PUT",
        "/cameras/test-camera-01",
        Some(update_data),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["id"], "test-camera-01");
    assert_eq!(json["name"], "Updated Camera Name");
    assert_eq!(json["enabled"], false);
}

#[tokio::test]
async fn test_cameras_delete() {
    let (mut app, _temp_dir, _config) = create_test_app().await;

    let (status, json) = request_json(&mut app, "DELETE", "/cameras/test-camera-01", None).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["camera_id"], "test-camera-01");

    // Verify it was deleted
    let (status, json) = request_json(&mut app, "GET", "/cameras", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json.as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn test_cameras_enable() {
    let (mut app, _temp_dir, _config) = create_test_app().await;

    // First disable it
    let update_data = json!({"enabled": false});
    request_json(
        &mut app,
        "PUT",
        "/cameras/test-camera-01",
        Some(update_data),
    )
    .await;

    // Now enable via endpoint
    let (status, json) = request_json(&mut app, "POST", "/cameras/test-camera-01/enable", None).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["enabled"], true);
}

#[tokio::test]
async fn test_cameras_disable() {
    let (mut app, _temp_dir, _config) = create_test_app().await;

    let (status, json) = request_json(&mut app, "POST", "/cameras/test-camera-01/disable", None).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["enabled"], false);
}

#[tokio::test]
async fn test_config_get_full() {
    let (mut app, _temp_dir, _config) = create_test_app().await;

    let (status, json) = request_json(&mut app, "GET", "/config", None).await;

    assert_eq!(status, StatusCode::OK);
    assert!(json["global"].is_object());
    assert!(json["storage"].is_object());
    assert!(json["cameras"].is_array());
    assert_eq!(json["global"]["log_level"], "debug");
}

#[tokio::test]
async fn test_config_get_global() {
    let (mut app, _temp_dir, _config) = create_test_app().await;

    let (status, json) = request_json(&mut app, "GET", "/config/global", None).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["log_level"], "debug");
    assert_eq!(json["max_log_files"], 7);
}

#[tokio::test]
async fn test_config_update_global() {
    let (mut app, _temp_dir, _config) = create_test_app().await;

    let update_data = json!({
        "log_level": "info",
        "max_log_files": 14
    });

    let (status, json) = request_json(&mut app, "PUT", "/config/global", Some(update_data)).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["log_level"], "info");
    assert_eq!(json["max_log_files"], 14);
}

#[tokio::test]
async fn test_config_get_storage() {
    let (mut app, _temp_dir, _config) = create_test_app().await;

    let (status, json) = request_json(&mut app, "GET", "/config/storage", None).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["base_directory"], "./recordings");
    assert_eq!(json["directory_structure"], "{camera_name}/{date}");
}

#[tokio::test]
async fn test_config_update_storage() {
    let (mut app, _temp_dir, _config) = create_test_app().await;

    let update_data = json!({
        "base_directory": "/var/lib/sec-cam/recordings"
    });

    let (status, json) = request_json(&mut app, "PUT", "/config/storage", Some(update_data)).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["base_directory"], "/var/lib/sec-cam/recordings");
}

#[tokio::test]
async fn test_recordings_list_empty() {
    let (mut app, _temp_dir, _config) = create_test_app().await;

    let (status, json) = request_json(&mut app, "GET", "/recordings", None).await;

    assert_eq!(status, StatusCode::OK);
    assert!(json["recordings"].is_array());
    assert_eq!(json["recordings"].as_array().unwrap().len(), 0);
    assert_eq!(json["total"], 0);
    assert_eq!(json["page"], 1);
}

#[tokio::test]
async fn test_exports_list_empty() {
    let (mut app, _temp_dir, _config) = create_test_app().await;

    let (status, json) = request_json(&mut app, "GET", "/exports", None).await;

    assert_eq!(status, StatusCode::OK);
    assert!(json["exports"].is_array());
    assert_eq!(json["exports"].as_array().unwrap().len(), 0);
    assert_eq!(json["total"], 0);
}

#[tokio::test]
async fn test_exports_create() {
    let (mut app, _temp_dir, _config) = create_test_app().await;

    let export_request = json!({
        "camera_id": "test-camera-01",
        "start_time": "2025-12-16T10:00:00Z",
        "duration_secs": 3600,
        "output_format": "mp4",
        "resolution": "1280x720",
        "speed_factor": 1.0
    });

    let (status, json) = request_json(&mut app, "POST", "/exports", Some(export_request)).await;

    assert_eq!(status, StatusCode::OK);
    assert!(json["job_id"].is_string());
    assert_eq!(json["camera_id"], "test-camera-01");
    assert_eq!(json["output_format"], "mp4");
    assert_eq!(json["status"], "pending");
}

#[tokio::test]
async fn test_exports_create_invalid_duration() {
    let (mut app, _temp_dir, _config) = create_test_app().await;

    let export_request = json!({
        "camera_id": "test-camera-01",
        "start_time": "2025-12-16T10:00:00Z",
        "duration_secs": 90000, // More than 24 hours
        "output_format": "mp4"
    });

    let (status, json) = request_json(&mut app, "POST", "/exports", Some(export_request)).await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(json["error"].as_str().unwrap().contains("24 hours"));
}

#[tokio::test]
async fn test_exports_create_invalid_speed_factor() {
    let (mut app, _temp_dir, _config) = create_test_app().await;

    let export_request = json!({
        "camera_id": "test-camera-01",
        "start_time": "2025-12-16T10:00:00Z",
        "duration_secs": 3600,
        "output_format": "mp4",
        "speed_factor": 10.0  // Out of range
    });

    let (status, json) = request_json(&mut app, "POST", "/exports", Some(export_request)).await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(json["error"].as_str().unwrap().contains("speed_factor"));
}

#[tokio::test]
async fn test_camera_validation_empty_id() {
    let (mut app, _temp_dir, _config) = create_test_app().await;

    let invalid_camera = json!({
        "id": "",
        "name": "Invalid Camera",
        "enabled": true,
        "rtsp_url": "rtsp://192.168.1.100:554/stream1",
        "username": "admin",
        "password": "password",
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
    });

    let (status, json) = request_json(&mut app, "POST", "/cameras", Some(invalid_camera)).await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(json["error"].as_str().unwrap().contains("Invalid"));
}

#[tokio::test]
async fn test_camera_validation_invalid_resolution() {
    let (mut app, _temp_dir, _config) = create_test_app().await;

    let invalid_camera = json!({
        "id": "test-invalid",
        "name": "Invalid Camera",
        "enabled": true,
        "rtsp_url": "rtsp://192.168.1.100:554/stream1",
        "username": "admin",
        "password": "password",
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
            "resolution": "invalid",  // Invalid format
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
    });

    let (status, json) = request_json(&mut app, "POST", "/cameras", Some(invalid_camera)).await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(json["error"].as_str().unwrap().contains("Invalid"));
}
