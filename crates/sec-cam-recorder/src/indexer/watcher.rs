use chrono::{DateTime, NaiveDateTime, Utc};
use notify::{Event, EventKind, RecursiveMode, Watcher as NotifyWatcher};
use sqlx::SqlitePool;
use std::path::{Path, PathBuf};
use tokio::sync::mpsc;
use tracing::{debug, error, info};

/// Recording indexer that watches for new files and indexes them immediately
pub struct RecordingIndexer {
    pool: SqlitePool,
    base_path: PathBuf,
}

impl RecordingIndexer {
    /// Create a new recording indexer
    pub fn new(pool: SqlitePool, base_path: PathBuf) -> Self {
        Self { pool, base_path }
    }

    /// Start watching for new recording files
    pub async fn start(self) -> anyhow::Result<()> {
        let (tx, mut rx) = mpsc::channel(100);
        let base_path = self.base_path.clone();

        info!(
            path = %base_path.display(),
            "Starting recording auto-indexer"
        );

        // Create file system watcher
        let mut watcher = notify::recommended_watcher(move |res: Result<Event, notify::Error>| {
            match res {
                Ok(event) => {
                    // Only handle file creation/modification events
                    if matches!(
                        event.kind,
                        EventKind::Create(_) | EventKind::Modify(_)
                    ) {
                        for path in event.paths {
                            if path.extension().and_then(|s| s.to_str()) == Some("mp4") {
                                let _ = tx.blocking_send(path);
                            }
                        }
                    }
                }
                Err(e) => error!("File watcher error: {}", e),
            }
        })?;

        // Watch the recordings directory recursively
        watcher.watch(&self.base_path, RecursiveMode::Recursive)?;
        info!("File system watcher initialized");

        // Keep watcher alive and process indexing events
        let pool = self.pool.clone();
        tokio::spawn(async move {
            while let Some(path) = rx.recv().await {
                // Small delay to ensure file is fully written
                tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

                // Verify file still exists and is complete
                if !is_file_complete(&path).await {
                    debug!(path = %path.display(), "File not ready, skipping");
                    continue;
                }

                match index_recording(&pool, &path).await {
                    Ok(()) => {
                        info!(
                            path = %path.display(),
                            "✓ Indexed recording immediately"
                        );
                    }
                    Err(e) => {
                        error!(
                            path = %path.display(),
                            error = %e,
                            "Failed to index recording"
                        );
                    }
                }
            }
        });

        // Keep the watcher alive (runs forever)
        std::future::pending::<()>().await;
        Ok(())
    }
}

/// Check if file is complete (no longer being written)
async fn is_file_complete(path: &Path) -> bool {
    // Check if file exists
    if !path.exists() {
        return false;
    }

    // Get current file size
    let size1 = match tokio::fs::metadata(path).await {
        Ok(meta) => meta.len(),
        Err(_) => return false,
    };

    // Wait a bit and check again
    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

    let size2 = match tokio::fs::metadata(path).await {
        Ok(meta) => meta.len(),
        Err(_) => return false,
    };

    // File is complete if size hasn't changed
    size1 == size2 && size1 > 0
}

/// Index a single recording file
async fn index_recording(pool: &SqlitePool, path: &Path) -> anyhow::Result<()> {
    let file_path = path.to_string_lossy().to_string();

    // Check if already indexed
    let existing = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM recordings WHERE file_path = ?"
    )
    .bind(&file_path)
    .fetch_one(pool)
    .await?;

    if existing > 0 {
        debug!(path = %path.display(), "Already indexed, skipping");
        return Ok(());
    }

    // Extract metadata from path
    let filename = path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| anyhow::anyhow!("Invalid filename"))?;

    let camera_name = path
        .parent()
        .and_then(|p| p.parent())
        .and_then(|p| p.file_name())
        .and_then(|s| s.to_str())
        .ok_or_else(|| anyhow::anyhow!("Cannot extract camera name from path"))?;

    // Parse timestamps from filename
    let start_time = parse_start_time_from_filename(filename)?;
    let end_time = parse_end_time_from_filename(filename).ok();

    // Get file metadata
    let metadata = tokio::fs::metadata(path).await?;
    let file_size_bytes = metadata.len() as i64;
    let created_at = metadata
        .created()
        .ok()
        .map(|t| DateTime::<Utc>::from(t))
        .unwrap_or_else(Utc::now);

    // Probe video metadata with FFprobe
    let (duration_secs, codec, resolution, fps) = probe_video_metadata(path).await;

    // Generate camera_id from camera_name
    let camera_id = format!("camera-{}", camera_name.to_lowercase().replace("_", "-"));

    // Insert into database
    sqlx::query(
        r#"
        INSERT INTO recordings (
            camera_id, camera_name, filename, file_path,
            start_time, end_time, created_at,
            duration_secs, file_size_bytes, codec, resolution, fps,
            status, indexed_at
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&camera_id)
    .bind(camera_name)
    .bind(filename)
    .bind(&file_path)
    .bind(start_time)
    .bind(end_time)
    .bind(created_at)
    .bind(duration_secs)
    .bind(file_size_bytes)
    .bind(&codec)
    .bind(&resolution)
    .bind(fps)
    .bind("active")
    .bind(Utc::now())
    .execute(pool)
    .await?;

    Ok(())
}

/// Parse start timestamp from filename
/// Example: Test_Camera_20251218_030002_20251217_210004_3d.mp4
/// Format: {camera}_{start_YYYYMMDD}_{start_HHMMSS}_{end_YYYYMMDD}_{end_HHMMSS}_{seq}.mp4
fn parse_start_time_from_filename(filename: &str) -> anyhow::Result<DateTime<Utc>> {
    let parts: Vec<&str> = filename.split('_').collect();

    // Find the first date pattern (YYYYMMDD) - this is the start date
    let date_part = parts.iter()
        .find(|p| p.len() == 8 && p.chars().all(|c| c.is_numeric()))
        .ok_or_else(|| anyhow::anyhow!("No date found in filename"))?;

    // Find the first time pattern (HHMMSS) after the date
    let date_index = parts.iter().position(|&p| p == *date_part).unwrap();
    let time_part = parts.get(date_index + 1)
        .filter(|p| p.len() == 6 && p.chars().all(|c| c.is_numeric()))
        .ok_or_else(|| anyhow::anyhow!("No time found after date"))?;

    let datetime_str = format!("{}{}", date_part, time_part);
    let naive_dt = NaiveDateTime::parse_from_str(&datetime_str, "%Y%m%d%H%M%S")?;

    Ok(DateTime::<Utc>::from_naive_utc_and_offset(naive_dt, Utc))
}

/// Parse end timestamp from filename
fn parse_end_time_from_filename(filename: &str) -> anyhow::Result<DateTime<Utc>> {
    let parts: Vec<&str> = filename.split('_').collect();

    if parts.len() < 6 {
        return Err(anyhow::anyhow!("Filename has fewer than 6 parts"));
    }

    // Format: {camera}_{start_date}_{start_time}_{end_date}_{end_time}_{seq}.mp4
    let date_part = parts[parts.len() - 3]; // End YYYYMMDD
    let time_part = parts[parts.len() - 2]; // End HHMMSS

    let datetime_str = format!("{}{}", date_part, time_part);
    let naive_dt = NaiveDateTime::parse_from_str(&datetime_str, "%Y%m%d%H%M%S")?;

    Ok(DateTime::<Utc>::from_naive_utc_and_offset(naive_dt, Utc))
}

/// Probe video metadata using FFprobe
async fn probe_video_metadata(path: &Path) -> (Option<i64>, Option<String>, Option<String>, Option<i64>) {
    let output = match tokio::process::Command::new("ffprobe")
        .args([
            "-v", "quiet",
            "-print_format", "json",
            "-show_format",
            "-show_streams",
        ])
        .arg(path)
        .output()
        .await
    {
        Ok(out) if out.status.success() => out,
        _ => return (None, None, None, None),
    };

    let probe_data: serde_json::Value = match serde_json::from_slice(&output.stdout) {
        Ok(data) => data,
        Err(_) => return (None, None, None, None),
    };

    // Extract duration
    let duration = probe_data
        .get("format")
        .and_then(|f| f.get("duration"))
        .and_then(|d| d.as_str())
        .and_then(|d| d.parse::<f64>().ok())
        .map(|d| d as i64);

    // Find video stream
    let video_stream = probe_data
        .get("streams")
        .and_then(|s| s.as_array())
        .and_then(|arr| {
            arr.iter()
                .find(|s| s.get("codec_type").and_then(|c| c.as_str()) == Some("video"))
        });

    let codec = video_stream
        .and_then(|s| s.get("codec_name"))
        .and_then(|c| c.as_str())
        .map(|s| s.to_string());

    let resolution = video_stream.and_then(|s| {
        let width = s.get("width")?.as_u64()?;
        let height = s.get("height")?.as_u64()?;
        Some(format!("{}x{}", width, height))
    });

    let fps = video_stream.and_then(|s| {
        let r_frame_rate = s.get("r_frame_rate")?.as_str()?;
        let parts: Vec<&str> = r_frame_rate.split('/').collect();
        if parts.len() == 2 {
            let num = parts[0].parse::<f64>().ok()?;
            let den = parts[1].parse::<f64>().ok()?;
            Some((num / den) as i64)
        } else {
            r_frame_rate.parse::<i64>().ok()
        }
    });

    (duration, codec, resolution, fps)
}
