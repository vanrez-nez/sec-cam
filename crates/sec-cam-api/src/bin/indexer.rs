use chrono::{DateTime, Utc};
use sec_cam_api::db::{init_database, models::NewRecording};
use sec_cam_common::storage::parse_timestamp_from_filename;
use tracing::{error, info};
use walkdir::WalkDir;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::fmt::init();

    info!("Starting recording indexer");

    // Get database path from environment or use default
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite://./sec-cam-api.db".to_string());

    // Get recordings directory from args or environment
    let recordings_dir = std::env::args()
        .nth(1)
        .or_else(|| std::env::var("RECORDINGS_DIR").ok())
        .unwrap_or_else(|| "/Users/vanrez/Documents/native_dev/sec-cam/recordings".to_string());

    info!("Database: {}", database_url);
    info!("Recordings directory: {}", recordings_dir);

    // Initialize database
    let pool = init_database(&database_url).await?;

    // Scan recordings directory
    let mut indexed_count = 0;
    let mut error_count = 0;

    for entry in WalkDir::new(&recordings_dir)
        .follow_links(false)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let path = entry.path();

        // Only process .mp4 files
        if !path.is_file() || path.extension().and_then(|s| s.to_str()) != Some("mp4") {
            continue;
        }

        match index_recording(&pool, path).await {
            Ok(_) => {
                indexed_count += 1;
                if indexed_count % 10 == 0 {
                    info!("Indexed {} recordings...", indexed_count);
                }
            }
            Err(e) => {
                error_count += 1;
                error!("Failed to index {:?}: {}", path, e);
            }
        }
    }

    info!(
        "Indexing complete: {} recordings indexed, {} errors",
        indexed_count, error_count
    );

    Ok(())
}

async fn index_recording(
    pool: &sqlx::SqlitePool,
    path: &std::path::Path,
) -> anyhow::Result<()> {
    let file_path = path.to_string_lossy().to_string();

    // Check if already indexed
    if let Some(_) = sec_cam_api::db::models::Recording::find_by_path(pool, &file_path).await? {
        return Ok(()); // Already indexed, skip
    }

    // Extract metadata from path
    // Path format: recordings/{camera_name}/{date}/{filename}.mp4
    // Filename format: {camera_name}_{timestamp1}_{timestamp2}_###.mp4
    let filename = path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| anyhow::anyhow!("Invalid filename"))?;

    let camera_name = path
        .parent()
        .and_then(|p| p.parent())
        .and_then(|p| p.file_name())
        .and_then(|s| s.to_str())
        .ok_or_else(|| anyhow::anyhow!("Cannot extract camera name"))?;

    // Parse timestamp from filename
    // Example: Test_Camera_20251216_224250_20251216_225451_016.mp4
    let start_time = parse_timestamp_from_filename(filename)
        .map_err(|e| anyhow::anyhow!("Failed to parse timestamp: {}", e))?;

    // Get file metadata
    let metadata = std::fs::metadata(path)?;
    let file_size_bytes = metadata.len() as i64;
    let created_at = metadata
        .created()
        .ok()
        .map(|t| DateTime::<Utc>::from(t))
        .unwrap_or_else(Utc::now);

    // Create recording entry
    let recording = NewRecording {
        camera_id: format!("camera-{}", camera_name.to_lowercase().replace("_", "-")),
        camera_name: camera_name.to_string(),
        filename: filename.to_string(),
        file_path: file_path.clone(),
        start_time,
        end_time: None, // Could use FFprobe here
        created_at,
        duration_secs: None, // Could use FFprobe here
        file_size_bytes,
        codec: None,       // Could use FFprobe here
        resolution: None,  // Could use FFprobe here
        fps: None,         // Could use FFprobe here
        status: "active".to_string(),
        indexed_at: Utc::now(),
    };

    // Insert into database
    sec_cam_api::db::models::Recording::insert(pool, recording).await?;

    Ok(())
}
