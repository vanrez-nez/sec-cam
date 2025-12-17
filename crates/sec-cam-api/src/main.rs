use axum::Router;
use std::net::SocketAddr;
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};
use tracing::info;
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

use sec_cam_api::{api, db};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::registry()
        .with(fmt::layer())
        .with(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info,sec_cam_api=debug")),
        )
        .init();

    info!("Starting sec-cam-api server");

    // Get database path from environment or use default
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite://./sec-cam-api.db".to_string());

    // Initialize database
    let pool = db::init_database(&database_url).await?;

    // Verify database health
    db::health_check(&pool).await?;
    info!("Database health check passed");

    // Create API router
    let app = Router::new()
        .route("/", axum::routing::get(|| async { "sec-cam API" }))
        .nest("/api/v1", api::create_router(pool))
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .layer(TraceLayer::new_for_http());

    // Get bind address from environment or use default
    let host = std::env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let port = std::env::var("PORT")
        .unwrap_or_else(|_| "8080".to_string())
        .parse::<u16>()?;

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    info!("Server listening on http://{}:{}", host, port);
    info!("API available at http://{}:{}/api/v1", host, port);
    info!("Health check: http://{}:{}/api/v1/health", host, port);

    // Start server
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
