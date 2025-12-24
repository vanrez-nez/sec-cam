pub mod auth;
pub mod cameras;
pub mod config;
pub mod exports;
pub mod recordings;

use axum::{middleware, routing::get, Router};
use parking_lot::RwLock;
use sec_cam_common::config::schema::AppConfig;
use sqlx::SqlitePool;
use std::sync::Arc;

use crate::auth::{middleware as auth_middleware, JwtSecret};
use crate::exports::WorkerPool;
use crate::mediamtx::MediaMtxClient;

/// Create API router with all endpoints
pub fn create_router(
    pool: SqlitePool,
    worker_pool: WorkerPool,
    config: Arc<RwLock<AppConfig>>,
    config_path: std::path::PathBuf,
    jwt_secret: Arc<JwtSecret>,
    mediamtx_client: Option<Arc<MediaMtxClient>>,
) -> Router {
    // Public auth endpoints (no authentication required)
    let auth_state = auth::AuthState {
        pool: pool.clone(),
        jwt_secret: jwt_secret.clone(),
    };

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
        mediamtx_client,
    };

    // Create config state
    let config_state = config::ConfigState {
        config: config.clone(),
        config_path,
    };

    let app = Router::new()
        // Public endpoints
        .route("/health", get(health_check))
        .nest("/auth", auth::router().with_state(auth_state))
        // Protected endpoints - require authentication (admin + viewer)
        .nest(
            "/recordings",
            recordings::router()
                .with_state(pool)
                .layer(middleware::from_fn_with_state(
                    jwt_secret.clone(),
                    auth_middleware::require_auth,
                )),
        )
        .nest(
            "/exports",
            exports::router()
                .with_state(exports_state)
                .layer(middleware::from_fn_with_state(
                    jwt_secret.clone(),
                    auth_middleware::require_auth,
                )),
        )
        // Admin-only endpoints
        .nest(
            "/cameras",
            cameras::router()
                .with_state(cameras_state)
                .layer(middleware::from_fn_with_state(
                    jwt_secret.clone(),
                    auth_middleware::require_admin,
                )),
        )
        .nest(
            "/config",
            config::router()
                .with_state(config_state)
                .layer(middleware::from_fn_with_state(
                    jwt_secret.clone(),
                    auth_middleware::require_admin,
                )),
        );

    app
}

/// Health check endpoint
async fn health_check() -> &'static str {
    "OK"
}
