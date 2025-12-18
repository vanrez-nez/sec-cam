pub mod cameras;
pub mod config;
pub mod exports;
pub mod recordings;

use axum::{routing::get, Router};
use parking_lot::RwLock;
use sec_cam_common::config::schema::AppConfig;
use sqlx::SqlitePool;
use std::sync::Arc;

use crate::exports::WorkerPool;

/// Create API router with all endpoints
pub fn create_router(
    pool: SqlitePool,
    worker_pool: WorkerPool,
    config: Arc<RwLock<AppConfig>>,
    config_path: std::path::PathBuf,
) -> Router {
    // Create exports state
    let exports_state = exports::ExportsState {
        pool: pool.clone(),
        worker_pool,
    };

    // Create cameras state
    let cameras_state = cameras::CamerasState {
        pool: pool.clone(),
        config: config.clone(),
        config_path: config_path.clone(),
    };

    // Create config state
    let config_state = config::ConfigState {
        config: config.clone(),
        config_path,
    };

    let app = Router::new()
        .route("/health", get(health_check))
        .nest("/recordings", recordings::router().with_state(pool))
        .nest("/exports", exports::router().with_state(exports_state))
        .nest("/cameras", cameras::router().with_state(cameras_state))
        .nest("/config", config::router().with_state(config_state));

    app
}

/// Health check endpoint
async fn health_check() -> &'static str {
    "OK"
}
