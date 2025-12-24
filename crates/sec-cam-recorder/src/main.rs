use sec_cam_common::{ConfigLoader, PathGenerator};
use sec_cam_recorder::{
    camera::{CameraMonitor, HealthMonitor, RtspStream},
    monitoring::init_logging,
    service::wait_for_shutdown_signal,
};
use std::path::PathBuf;
use std::fs::File;
use fs2::FileExt;
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;
use tracing::{error, info, warn};

fn acquire_single_instance(lock_path: &str) -> std::io::Result<File> {
    let file = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .open(lock_path)?;

    if let Err(err) = file.try_lock_exclusive() {
        if err.kind() == std::io::ErrorKind::WouldBlock {
            return Err(std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                format!("another instance is already running (lock: {})", lock_path),
            ));
        }
        return Err(err);
    }

    Ok(file)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load configuration
    let config_path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "config.json".to_string());

    let config_loader = ConfigLoader::load(&config_path)?;
    let config = config_loader.get_config();

    // Initialize logging
    let _guard = init_logging(&config.global)?;

    // Ensure single instance
    let _instance_lock = match acquire_single_instance("/tmp/sec-cam-recorder.lock") {
        Ok(lock) => lock,
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            warn!("{}", e);
            return Ok(());
        }
        Err(e) => {
            error!("Failed to acquire instance lock: {}", e);
            return Err(e.into());
        }
    };

    info!("sec-cam starting...");
    info!("Configuration loaded from: {}", config_path);

    // Check for ffmpeg
    match tokio::process::Command::new("ffmpeg")
        .arg("-version")
        .output()
        .await
    {
        Ok(output) => {
            let version = String::from_utf8_lossy(&output.stdout);
            let first_line = version.lines().next().unwrap_or("unknown");
            info!("FFmpeg found: {}", first_line);
        }
        Err(e) => {
            error!("FFmpeg not found: {}", e);
            error!("Please install FFmpeg to use sec-cam");
            return Err(anyhow::anyhow!("FFmpeg not found"));
        }
    }

    // Create path generator
    let path_generator = PathGenerator::new(
        PathBuf::from(&config.storage.base_directory),
        config.storage.directory_structure.clone(),
        config.storage.filename_pattern.clone(),
    );

    // Initialize database for auto-indexing and status tracking (if feature enabled)
    #[cfg(feature = "auto-index")]
    let status_tracker_opt = {
        let database_url = std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| "sqlite://./sec-cam-api.db".to_string());

        info!("Connecting to database for auto-indexing and status tracking: {}", database_url);

        match sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(5)
            .connect(&database_url)
            .await
        {
            Ok(pool) => {
                info!("Database connected successfully");

                // Start auto-indexer in background
                let indexer_pool = pool.clone();
                let indexer = sec_cam_recorder::indexer::RecordingIndexer::new(
                    indexer_pool,
                    PathBuf::from(&config.storage.base_directory),
                );

                tokio::spawn(async move {
                    if let Err(e) = indexer.start().await {
                        error!("Auto-indexer error: {}", e);
                    }
                });

                info!("Auto-indexer started - recordings will be indexed immediately");

                // Create status tracker for camera monitoring
                let status_tracker = sec_cam_recorder::status::StatusTracker::new(pool);
                Some(std::sync::Arc::new(status_tracker))
            }
            Err(e) => {
                warn!("Failed to connect to database: {}", e);
                warn!("Continuing without auto-indexing and status tracking.");
                None
            }
        }
    };

    #[cfg(not(feature = "auto-index"))]
    let status_tracker_opt: Option<std::sync::Arc<sec_cam_recorder::status::StatusTracker>> = None;

    #[cfg(not(feature = "auto-index"))]
    {
        info!("Auto-indexing disabled (feature not enabled)");
    }

    // Create global shutdown token
    let shutdown_token = CancellationToken::new();

    // Track monitoring tasks
    let mut monitor_tasks: Vec<JoinHandle<sec_cam_recorder::Result<()>>> = Vec::new();

    // Track preview generation tasks
    let mut preview_tasks: Vec<JoinHandle<sec_cam_recorder::Result<()>>> = Vec::new();

    // Create preview base directory
    let preview_base_dir = std::path::PathBuf::from("./previews");
    if let Err(e) = tokio::fs::create_dir_all(&preview_base_dir).await {
        error!(
            error = %e,
            path = %preview_base_dir.display(),
            "Failed to create preview base directory"
        );
    }

    // Start enabled cameras with monitoring
    for camera_config in &config.cameras {
        if !camera_config.enabled {
            info!(
                camera = %camera_config.id,
                "Camera disabled, skipping"
            );
            continue;
        }

        info!(
            camera = %camera_config.id,
            name = %camera_config.name,
            "Starting camera with reconnection monitoring"
        );

        // Create stream
        let stream = RtspStream::new(camera_config.clone(), path_generator.clone());

        // Create health monitor using max_attempts from reconnect config
        let health_monitor = HealthMonitor::new(camera_config.reconnect.max_attempts);

        // Create camera monitor
        let monitor = CameraMonitor::new(
            stream,
            health_monitor,
            camera_config.reconnect.clone(),
            shutdown_token.clone(),
            #[cfg(feature = "auto-index")]
            status_tracker_opt.clone(),
        );

        // Spawn monitoring task
        let task = tokio::spawn(async move { monitor.run().await });

        monitor_tasks.push(task);

        // Start preview generator if enabled
        if camera_config.preview.enabled {
            let preview_generator = sec_cam_recorder::preview::PreviewGenerator::new(
                camera_config.clone(),
                preview_base_dir.clone(),
                shutdown_token.clone(),
            );

            let preview_task = tokio::spawn(async move { preview_generator.run().await });

            preview_tasks.push(preview_task);

            info!(
                camera = %camera_config.id,
                "Preview generator started"
            );
        }
    }

    if monitor_tasks.is_empty() {
        warn!("No enabled cameras configured");
    } else {
        info!(
            "Started monitoring for {} camera(s)",
            monitor_tasks.len()
        );
    }

    // Wait for shutdown signal
    info!("Recording... Press Ctrl+C to stop");
    wait_for_shutdown_signal().await;

    info!("Shutting down gracefully...");

    // Cancel all monitoring and preview tasks
    shutdown_token.cancel();

    // Combine all tasks for shutdown
    let all_tasks: Vec<_> = monitor_tasks
        .into_iter()
        .chain(preview_tasks.into_iter())
        .collect();

    // Wait for all tasks to complete with timeout
    let shutdown_timeout = tokio::time::Duration::from_secs(15);
    match tokio::time::timeout(shutdown_timeout, futures::future::join_all(all_tasks)).await {
        Ok(results) => {
            for (idx, result) in results.into_iter().enumerate() {
                match result {
                    Ok(Ok(_)) => {
                        info!(task = idx, "Task shut down cleanly");
                    }
                    Ok(Err(e)) => {
                        error!(task = idx, error = %e, "Task error during shutdown");
                    }
                    Err(e) => {
                        error!(task = idx, error = %e, "Task panicked");
                    }
                }
            }
        }
        Err(_) => {
            warn!("Shutdown timeout exceeded, some tasks may not have completed");
        }
    }

    info!("Shutdown complete");
    Ok(())
}
