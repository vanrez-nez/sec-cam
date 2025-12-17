use chrono::{DateTime, NaiveDateTime, Utc};
use sec_cam_api::db::{init_database, models::NewRecording};
use sec_cam_common::storage::parse_timestamp_from_filename;
use serde::Deserialize;
use std::process::Command;
use tracing::{error, info, warn};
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

#[derive(Debug, Deserialize)]
struct FFprobeOutput {
    format: FFprobeFormat,
    streams: Vec<FFprobeStream>,
}

#[derive(Debug, Deserialize)]
struct FFprobeFormat {
    duration: Option<String>,
}

#[derive(Debug, Deserialize)]
struct FFprobeStream {
    codec_type: Option<String>,
    codec_name: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
    r_frame_rate: Option<String>,
}

fn parse_end_time_from_filename(filename: &str) -> anyhow::Result<DateTime<Utc>> {
    let parts: Vec<&str> = filename.split('_').collect();

    if parts.len() < 6 {
        return Err(anyhow::anyhow!(
            "Expected at least 6 parts separated by underscores, got {}",
            parts.len()
        ));
    }

    // Format: {camera_name}_{start_date}_{start_time}_{end_date}_{end_time}_{seq}.mp4
    let date_part = parts[parts.len() - 3]; // End YYYYMMDD
    let time_part = parts[parts.len() - 2]; // End HHMMSS
    let datetime_str = format!("{}{}", date_part, time_part);

    let naive_dt = NaiveDateTime::parse_from_str(&datetime_str, "%Y%m%d%H%M%S")
        .map_err(|e| anyhow::anyhow!("Failed to parse end timestamp from '{}': {}", datetime_str, e))?;

    Ok(DateTime::<Utc>::from_naive_utc_and_offset(naive_dt, Utc))
}

fn probe_video_metadata(path: &std::path::Path) -> Option<FFprobeOutput> {
    let output = Command::new("ffprobe")
        .args([
            "-v", "quiet",
            "-print_format", "json",
            "-show_format",
            "-show_streams",
            path.to_str()?,
        ])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    serde_json::from_slice(&output.stdout).ok()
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

    // Parse timestamps from filename
    // Example: Test_Camera_20251216_224250_20251216_225451_016.mp4
    let start_time = parse_timestamp_from_filename(filename)
        .map_err(|e| anyhow::anyhow!("Failed to parse start timestamp: {}", e))?;

    let end_time = parse_end_time_from_filename(filename)
        .map_err(|e| {
            warn!("Failed to parse end timestamp from {}: {}", filename, e);
            e
        })
        .ok();

    // Get file metadata
    let metadata = std::fs::metadata(path)?;
    let file_size_bytes = metadata.len() as i64;
    let created_at = metadata
        .created()
        .ok()
        .map(|t| DateTime::<Utc>::from(t))
        .unwrap_or_else(Utc::now);

    // Probe video metadata with FFprobe
    let probe_data = probe_video_metadata(path);

    let (duration_secs, codec, resolution, fps) = if let Some(probe) = probe_data {
        // Extract duration
        let duration = probe.format.duration
            .and_then(|d| d.parse::<f64>().ok())
            .map(|d| d as i64);

        // Find video stream
        let video_stream = probe.streams.iter()
            .find(|s| s.codec_type.as_deref() == Some("video"));

        let codec = video_stream.and_then(|s| s.codec_name.clone());

        let resolution = video_stream.and_then(|s| {
            match (s.width, s.height) {
                (Some(w), Some(h)) => Some(format!("{}x{}", w, h)),
                _ => None,
            }
        });

        let fps = video_stream.and_then(|s| {
            s.r_frame_rate.as_ref().and_then(|r| {
                // Parse frame rate like "30/1" or "30000/1001"
                let parts: Vec<&str> = r.split('/').collect();
                if parts.len() == 2 {
                    let num = parts[0].parse::<f64>().ok()?;
                    let den = parts[1].parse::<f64>().ok()?;
                    Some((num / den) as i64)
                } else {
                    r.parse::<i64>().ok()
                }
            })
        });

        (duration, codec, resolution, fps)
    } else {
        warn!("Failed to probe video metadata for {}", filename);
        (None, None, None, None)
    };

    // Create recording entry
    let recording = NewRecording {
        camera_id: format!("camera-{}", camera_name.to_lowercase().replace("_", "-")),
        camera_name: camera_name.to_string(),
        filename: filename.to_string(),
        file_path: file_path.clone(),
        start_time,
        end_time,
        created_at,
        duration_secs,
        file_size_bytes,
        codec,
        resolution,
        fps,
        status: "active".to_string(),
        indexed_at: Utc::now(),
    };

    // Insert into database
    sec_cam_api::db::models::Recording::insert(pool, recording).await?;

    Ok(())
}
