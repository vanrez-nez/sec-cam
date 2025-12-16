use sec_cam::{
    camera::RtspStream,
    config::ConfigLoader,
    monitoring::init_logging,
    service::wait_for_shutdown_signal,
    storage::PathGenerator,
};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{error, info, warn};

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

    // Start enabled cameras
    let mut streams: Vec<Arc<Mutex<RtspStream>>> = Vec::new();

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
            "Starting camera"
        );

        let stream = RtspStream::new(camera_config.clone(), path_generator.clone());
        let stream = Arc::new(Mutex::new(stream));
        streams.push(stream.clone());

        // Start stream in background task
        let camera_id = camera_config.id.clone();
        tokio::spawn(async move {
            let mut stream = stream.lock().await;
            match stream.start().await {
                Ok(_) => {
                    info!(camera = %camera_id, "Camera started successfully");
                }
                Err(e) => {
                    error!(camera = %camera_id, error = %e, "Failed to start camera");
                }
            }
        });
    }

    if streams.is_empty() {
        warn!("No enabled cameras configured");
    } else {
        info!("Started {} camera(s)", streams.len());
    }

    // Wait for shutdown signal
    info!("Recording... Press Ctrl+C to stop");
    wait_for_shutdown_signal().await;

    info!("Shutting down gracefully...");

    // Stop all streams
    for stream in streams {
        let mut stream = stream.lock().await;
        if let Err(e) = stream.stop().await {
            error!("Error stopping stream: {}", e);
        }
    }

    info!("Shutdown complete");
    Ok(())
}
