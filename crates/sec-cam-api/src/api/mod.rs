pub mod recordings;

use axum::{routing::get, Router};
use sqlx::SqlitePool;

/// Create API router with all endpoints
pub fn create_router(pool: SqlitePool) -> Router {
    let app: Router<SqlitePool> = Router::new()
        .route("/health", get(health_check))
        .nest("/recordings", recordings::router());

    app.with_state(pool)
}

/// Health check endpoint
async fn health_check() -> &'static str {
    "OK"
}
