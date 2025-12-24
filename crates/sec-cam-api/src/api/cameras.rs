use axum::{
    extract::{Path, State},
    routing::{get, post},
    Json, Router,
};
use parking_lot::RwLock;
use sec_cam_common::config::schema::{AppConfig, CameraConfig};
use sqlx::SqlitePool;
use std::sync::Arc;

use crate::db::models::{
    CameraStatus, CameraStatusResponse, CameraWithStatus, CreateCameraRequest,
    UpdateCameraRequest,
};
use crate::error::{ApiError, ApiResult};
use crate::mediamtx::{MediaMtxClient, WebRtcSessionInfo};

/// Shared state for cameras router
#[derive(Clone)]
pub struct CamerasState {
    pub pool: SqlitePool,
    pub config: Arc<RwLock<AppConfig>>,
    pub config_path: std::path::PathBuf,
    pub mediamtx_client: Option<Arc<MediaMtxClient>>,
}

/// Create cameras router
pub fn router() -> Router<CamerasState> {
    Router::new()
        .route("/", get(list_cameras_handler).post(create_camera_handler))
        .route(
            "/:id",
            get(get_camera_handler)
                .put(update_camera_handler)
                .delete(delete_camera_handler),
        )
        .route("/:id/enable", post(enable_camera_handler))
        .route("/:id/disable", post(disable_camera_handler))
        .route("/:id/preview", get(get_preview_handler))
        .route("/:id/webrtc/info", get(get_webrtc_info_handler))
        .route("/:id/webrtc/session", post(create_webrtc_session_handler))
}

/// List all cameras with their status
async fn list_cameras_handler(
    State(state): State<CamerasState>,
) -> ApiResult<Json<Vec<CameraWithStatus>>> {
    let cameras = {
        let config = state.config.read();
        config.cameras.clone()
    };

    // Fetch status for each camera
    let mut result = Vec::new();
    for camera in cameras {
        let status = CameraStatus::find_by_id(&state.pool, &camera.id)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?
            .map(CameraStatusResponse::from);

        let preview_url = generate_preview_url(&camera);

        result.push(CameraWithStatus {
            config: camera,
            status,
            preview_url,
        });
    }

    Ok(Json(result))
}

/// Get a specific camera by ID
async fn get_camera_handler(
    State(state): State<CamerasState>,
    Path(id): Path<String>,
) -> ApiResult<Json<CameraWithStatus>> {
    let camera = {
        let config = state.config.read();
        config
            .cameras
            .iter()
            .find(|c| c.id == id)
            .cloned()
            .ok_or_else(|| ApiError::NotFound(format!("Camera {} not found", id)))?
    };

    let status = CameraStatus::find_by_id(&state.pool, &id)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?
        .map(CameraStatusResponse::from);

    let preview_url = generate_preview_url(&camera);

    Ok(Json(CameraWithStatus {
        config: camera,
        status,
        preview_url,
    }))
}

/// Create a new camera
async fn create_camera_handler(
    State(state): State<CamerasState>,
    Json(request): Json<CreateCameraRequest>,
) -> ApiResult<Json<CameraWithStatus>> {
    // Create camera config from request
    let camera_config = CameraConfig {
        id: request.id.clone(),
        name: request.name,
        enabled: request.enabled,
        rtsp_url: request.rtsp_url,
        username: request.username,
        password: request.password,
        recording: request.recording,
        preview: request.preview,
        retention: request.retention,
        reconnect: request.reconnect,
    };

    // Validate the camera config
    camera_config.validate().map_err(|e| {
        ApiError::InvalidInput(format!("Invalid camera configuration: {}", e))
    })?;

    // Add to config
    {
        let mut config = state.config.write();

        // Check if camera ID already exists
        if config.cameras.iter().any(|c| c.id == camera_config.id) {
            return Err(ApiError::InvalidInput(format!(
                "Camera with ID {} already exists",
                camera_config.id
            )));
        }

        config.cameras.push(camera_config.clone());
    }

    // Persist to file
    persist_config(&state.config, &state.config_path)?;

    let preview_url = generate_preview_url(&camera_config);

    Ok(Json(CameraWithStatus {
        config: camera_config,
        status: None,
        preview_url,
    }))
}

/// Update a camera configuration
async fn update_camera_handler(
    State(state): State<CamerasState>,
    Path(id): Path<String>,
    Json(request): Json<UpdateCameraRequest>,
) -> ApiResult<Json<CameraWithStatus>> {
    let updated_camera = {
        let mut config = state.config.write();

        let camera = config
            .cameras
            .iter_mut()
            .find(|c| c.id == id)
            .ok_or_else(|| ApiError::NotFound(format!("Camera {} not found", id)))?;

        // Apply updates
        if let Some(name) = request.name {
            camera.name = name;
        }
        if let Some(enabled) = request.enabled {
            camera.enabled = enabled;
        }
        if let Some(rtsp_url) = request.rtsp_url {
            camera.rtsp_url = rtsp_url;
        }
        if let Some(username) = request.username {
            camera.username = username;
        }
        if let Some(password) = request.password {
            camera.password = password;
        }
        if let Some(recording) = request.recording {
            camera.recording = recording;
        }
        if let Some(preview) = request.preview {
            camera.preview = preview;
        }
        if let Some(retention) = request.retention {
            camera.retention = retention;
        }
        if let Some(reconnect) = request.reconnect {
            camera.reconnect = reconnect;
        }

        // Validate the updated config
        camera.validate().map_err(|e| {
            ApiError::InvalidInput(format!("Invalid camera configuration: {}", e))
        })?;

        camera.clone()
    };

    // Persist to file
    persist_config(&state.config, &state.config_path)?;

    let status = CameraStatus::find_by_id(&state.pool, &id)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?
        .map(CameraStatusResponse::from);

    let preview_url = generate_preview_url(&updated_camera);

    Ok(Json(CameraWithStatus {
        config: updated_camera,
        status,
        preview_url,
    }))
}

/// Delete a camera
async fn delete_camera_handler(
    State(state): State<CamerasState>,
    Path(id): Path<String>,
) -> ApiResult<Json<serde_json::Value>> {
    {
        let mut config = state.config.write();

        let index = config
            .cameras
            .iter()
            .position(|c| c.id == id)
            .ok_or_else(|| ApiError::NotFound(format!("Camera {} not found", id)))?;

        config.cameras.remove(index);
    }

    // Persist to file
    persist_config(&state.config, &state.config_path)?;

    Ok(Json(serde_json::json!({
        "message": "Camera deleted successfully",
        "camera_id": id
    })))
}

/// Enable a camera
async fn enable_camera_handler(
    State(state): State<CamerasState>,
    Path(id): Path<String>,
) -> ApiResult<Json<CameraWithStatus>> {
    let updated_camera = {
        let mut config = state.config.write();

        let camera = config
            .cameras
            .iter_mut()
            .find(|c| c.id == id)
            .ok_or_else(|| ApiError::NotFound(format!("Camera {} not found", id)))?;

        camera.enabled = true;
        camera.clone()
    };

    // Persist to file
    persist_config(&state.config, &state.config_path)?;

    let status = CameraStatus::find_by_id(&state.pool, &id)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?
        .map(CameraStatusResponse::from);

    let preview_url = generate_preview_url(&updated_camera);

    Ok(Json(CameraWithStatus {
        config: updated_camera,
        status,
        preview_url,
    }))
}

/// Disable a camera
async fn disable_camera_handler(
    State(state): State<CamerasState>,
    Path(id): Path<String>,
) -> ApiResult<Json<CameraWithStatus>> {
    let updated_camera = {
        let mut config = state.config.write();

        let camera = config
            .cameras
            .iter_mut()
            .find(|c| c.id == id)
            .ok_or_else(|| ApiError::NotFound(format!("Camera {} not found", id)))?;

        camera.enabled = false;
        camera.clone()
    };

    // Persist to file
    persist_config(&state.config, &state.config_path)?;

    let status = CameraStatus::find_by_id(&state.pool, &id)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?
        .map(CameraStatusResponse::from);

    let preview_url = generate_preview_url(&updated_camera);

    Ok(Json(CameraWithStatus {
        config: updated_camera,
        status,
        preview_url,
    }))
}

/// Serve camera preview image
async fn get_preview_handler(
    State(state): State<CamerasState>,
    Path(id): Path<String>,
) -> ApiResult<axum::response::Response> {
    use axum::body::Body;
    use axum::http::{header, StatusCode};
    use axum::response::Response;

    // Verify camera exists
    {
        let config = state.config.read();
        config
            .cameras
            .iter()
            .find(|c| c.id == id)
            .ok_or_else(|| ApiError::NotFound(format!("Camera {} not found", id)))?;
    }

    // Build preview file path
    let preview_path = format!("./previews/{}/preview.jpg", id);
    let path = std::path::Path::new(&preview_path);

    // Check if preview exists
    if !path.exists() {
        return Err(ApiError::NotFound(format!(
            "No preview available for camera {}",
            id
        )));
    }

    // Read file
    let file_data = tokio::fs::read(path)
        .await
        .map_err(|e| ApiError::Internal(format!("Failed to read preview: {}", e)))?;

    // Get file metadata for last modified
    let metadata = tokio::fs::metadata(path)
        .await
        .map_err(|e| ApiError::Internal(format!("Failed to read metadata: {}", e)))?;

    // Build response
    let mut response = Response::new(Body::from(file_data));
    *response.status_mut() = StatusCode::OK;

    response.headers_mut().insert(
        header::CONTENT_TYPE,
        axum::http::HeaderValue::from_static("image/jpeg"),
    );

    // Add cache headers (cache for 30 seconds)
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        axum::http::HeaderValue::from_static("public, max-age=30"),
    );

    // Add Last-Modified header
    if let Ok(modified) = metadata.modified() {
        if let Ok(duration) = modified.duration_since(std::time::UNIX_EPOCH) {
            use chrono::{DateTime, Utc};
            if let Some(datetime) = DateTime::<Utc>::from_timestamp(duration.as_secs() as i64, 0) {
                let formatted = datetime.format("%a, %d %b %Y %H:%M:%S GMT").to_string();
                if let Ok(value) = axum::http::HeaderValue::from_str(&formatted) {
                    response.headers_mut().insert(header::LAST_MODIFIED, value);
                }
            }
        }
    }

    Ok(response)
}

/// Get WebRTC info for live streaming
async fn get_webrtc_info_handler(
    State(state): State<CamerasState>,
    Path(id): Path<String>,
) -> ApiResult<Json<WebRtcSessionInfo>> {
    // Verify camera exists and is in live mode
    let camera = {
        let config = state.config.read();
        config
            .cameras
            .iter()
            .find(|c| c.id == id)
            .cloned()
            .ok_or_else(|| ApiError::NotFound(format!("Camera {} not found", id)))?
    };

    // Check if preview is enabled and in live mode
    if !camera.preview.enabled {
        return Err(ApiError::InvalidInput(format!(
            "Camera {} does not have preview enabled",
            id
        )));
    }

    if camera.preview.mode != "live" {
        return Err(ApiError::InvalidInput(format!(
            "Camera {} is not in live preview mode (current mode: {})",
            id, camera.preview.mode
        )));
    }

    // Check if MediaMTX client is available
    let mediamtx_client = state
        .mediamtx_client
        .as_ref()
        .ok_or_else(|| ApiError::Internal("MediaMTX is not available".to_string()))?;

    // Get WHEP URL from MediaMTX client
    let whep_url = mediamtx_client.get_whep_url(&id);

    Ok(Json(WebRtcSessionInfo { whep_url }))
}

/// Create a WebRTC session record for monitoring
async fn create_webrtc_session_handler(
    State(state): State<CamerasState>,
    Path(id): Path<String>,
) -> ApiResult<Json<serde_json::Value>> {
    use chrono::Utc;

    // Verify camera exists
    {
        let config = state.config.read();
        config
            .cameras
            .iter()
            .find(|c| c.id == id)
            .ok_or_else(|| ApiError::NotFound(format!("Camera {} not found", id)))?;
    }

    // Create session record
    let session_id = uuid::Uuid::new_v4().to_string();
    let now = Utc::now();

    sqlx::query(
        r#"
        INSERT INTO stream_sessions (session_id, camera_id, started_at, last_activity)
        VALUES (?, ?, ?, ?)
        "#,
    )
    .bind(&session_id)
    .bind(&id)
    .bind(&now)
    .bind(&now)
    .execute(&state.pool)
    .await
    .map_err(|e| ApiError::Internal(format!("Failed to create session: {}", e)))?;

    Ok(Json(serde_json::json!({
        "session_id": session_id,
        "camera_id": id,
        "started_at": now
    })))
}

/// Generate preview URL for a camera
fn generate_preview_url(camera: &sec_cam_common::config::schema::CameraConfig) -> Option<String> {
    if camera.preview.enabled {
        match camera.preview.mode.as_str() {
            "static" => Some(format!("/cameras/{}/preview", camera.id)),
            "live" => Some(format!("/cameras/{}/webrtc/info", camera.id)),
            _ => None,
        }
    } else {
        None
    }
}

/// Persist configuration to file
fn persist_config(
    config: &Arc<RwLock<AppConfig>>,
    config_path: &std::path::Path,
) -> ApiResult<()> {
    let config_data = config.read();
    let json = serde_json::to_string_pretty(&*config_data)
        .map_err(|e| ApiError::Internal(format!("Failed to serialize config: {}", e)))?;

    std::fs::write(config_path, json)
        .map_err(|e| ApiError::Internal(format!("Failed to write config file: {}", e)))?;

    Ok(())
}
