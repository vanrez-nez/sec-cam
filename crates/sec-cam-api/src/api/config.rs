use axum::{
    extract::State,
    routing::get,
    Json, Router,
};
use parking_lot::RwLock;
use sec_cam_common::config::schema::{AppConfig, GlobalConfig, StorageConfig};
use std::sync::Arc;

use crate::db::models::{SystemConfig, UpdateGlobalConfigRequest, UpdateStorageConfigRequest};
use crate::error::{ApiError, ApiResult};

/// Shared state for config router
#[derive(Clone)]
pub struct ConfigState {
    pub config: Arc<RwLock<AppConfig>>,
    pub config_path: std::path::PathBuf,
}

/// Create config router
pub fn router() -> Router<ConfigState> {
    Router::new()
        .route("/", get(get_config))
        .route("/global", get(get_global_config).put(update_global_config))
        .route("/storage", get(get_storage_config).put(update_storage_config))
}

/// Get full system configuration
async fn get_config(State(state): State<ConfigState>) -> ApiResult<Json<SystemConfig>> {
    let config = state.config.read().clone();
    Ok(Json(config))
}

/// Get global configuration
async fn get_global_config(State(state): State<ConfigState>) -> ApiResult<Json<GlobalConfig>> {
    let config = state.config.read();
    Ok(Json(config.global.clone()))
}

/// Update global configuration
async fn update_global_config(
    State(state): State<ConfigState>,
    Json(request): Json<UpdateGlobalConfigRequest>,
) -> ApiResult<Json<GlobalConfig>> {
    let updated_global = {
        let mut config = state.config.write();

        // Apply updates
        if let Some(log_level) = request.log_level {
            config.global.log_level = log_level;
        }
        if let Some(log_directory) = request.log_directory {
            config.global.log_directory = log_directory;
        }
        if let Some(max_log_files) = request.max_log_files {
            config.global.max_log_files = max_log_files;
        }
        if let Some(health_check_interval_secs) = request.health_check_interval_secs {
            config.global.health_check_interval_secs = health_check_interval_secs;
        }
        if let Some(max_restart_attempts) = request.max_restart_attempts {
            config.global.max_restart_attempts = max_restart_attempts;
        }
        if let Some(restart_backoff_secs) = request.restart_backoff_secs {
            config.global.restart_backoff_secs = restart_backoff_secs;
        }
        if let Some(camera_probe_interval_secs) = request.camera_probe_interval_secs {
            config.global.camera_probe_interval_secs = camera_probe_interval_secs;
        }
        if let Some(camera_probe_timeout_secs) = request.camera_probe_timeout_secs {
            config.global.camera_probe_timeout_secs = camera_probe_timeout_secs;
        }

        config.global.clone()
    };

    // Persist to file
    persist_config(&state.config, &state.config_path)?;

    Ok(Json(updated_global))
}

/// Get storage configuration
async fn get_storage_config(State(state): State<ConfigState>) -> ApiResult<Json<StorageConfig>> {
    let config = state.config.read();
    Ok(Json(config.storage.clone()))
}

/// Update storage configuration
async fn update_storage_config(
    State(state): State<ConfigState>,
    Json(request): Json<UpdateStorageConfigRequest>,
) -> ApiResult<Json<StorageConfig>> {
    let updated_storage = {
        let mut config = state.config.write();

        // Apply updates
        if let Some(base_directory) = request.base_directory {
            config.storage.base_directory = base_directory;
        }
        if let Some(directory_structure) = request.directory_structure {
            config.storage.directory_structure = directory_structure;
        }
        if let Some(filename_pattern) = request.filename_pattern {
            config.storage.filename_pattern = filename_pattern;
        }

        config.storage.clone()
    };

    // Persist to file
    persist_config(&state.config, &state.config_path)?;

    Ok(Json(updated_storage))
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
