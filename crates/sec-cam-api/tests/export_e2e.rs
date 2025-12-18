use chrono::{DateTime, Utc};
use sec_cam_api::db;
use sec_cam_api::db::models::{ExportJob, NewRecording};
use sec_cam_api::exports::processor::process_export;
use sqlx::SqlitePool;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use tempfile::TempDir;

/// Helper to probe video duration using ffprobe
fn probe_duration_seconds(path: &PathBuf) -> Option<f64> {
    let output = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "default=noprint_wrappers=1:nokey=1",
            path.to_str()?,
        ])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse::<f64>()
        .ok()
}

/// Helper to check if ffmpeg/ffprobe are available
fn has_ffmpeg() -> bool {
    Command::new("ffmpeg")
        .arg("-version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
        && Command::new("ffprobe")
            .arg("-version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
}

/// Find real recording files in the recordings directory
fn find_real_recordings() -> anyhow::Result<Vec<PathBuf>> {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let workspace_root = manifest_dir
        .parent()
        .and_then(|p| p.parent())
        .ok_or_else(|| anyhow::anyhow!("workspace root not found"))?;

    let base_dir = workspace_root.join("recordings");
    if !base_dir.exists() {
        return Err(anyhow::anyhow!(
            "recordings directory not found at {:?}",
            base_dir
        ));
    }

    let mut recordings = Vec::new();

    // Walk through recordings directory structure
    for camera_entry in fs::read_dir(&base_dir)? {
        let camera_path = camera_entry?.path();
        if !camera_path.is_dir() {
            continue;
        }

        for date_entry in fs::read_dir(&camera_path)? {
            let date_path = date_entry?.path();
            if !date_path.is_dir() {
                continue;
            }

            for file_entry in fs::read_dir(&date_path)? {
                let file_path = file_entry?.path();
                if file_path.extension().map(|e| e == "mp4").unwrap_or(false) {
                    // Verify it's a valid video file
                    if probe_duration_seconds(&file_path).is_some() {
                        recordings.push(file_path);
                    }
                }
            }
        }
    }

    recordings.sort();
    Ok(recordings)
}

/// Parse timestamp from filename
fn parse_recording_time(filename: &str) -> Option<DateTime<Utc>> {
    // Example: Test_Camera_20251218_030002_20251217_210004_3d.mp4
    // Format: {camera}_{YYYYMMDD}_{HHMMSS}_{YYYYMMDD}_{HHMMSS}_{segment}.mp4
    let parts: Vec<&str> = filename.split('_').collect();
    if parts.len() < 3 {
        return None;
    }

    // Find date and time parts (YYYYMMDD and HHMMSS)
    let date_str = parts.iter().find(|p| p.len() == 8 && p.chars().all(|c| c.is_numeric()))?;
    let time_str = parts.iter().find(|p| p.len() == 6 && p.chars().all(|c| c.is_numeric()))?;

    // Parse date: YYYYMMDD
    let year: i32 = date_str[0..4].parse().ok()?;
    let month: u32 = date_str[4..6].parse().ok()?;
    let day: u32 = date_str[6..8].parse().ok()?;

    // Parse time: HHMMSS
    let hour: u32 = time_str[0..2].parse().ok()?;
    let min: u32 = time_str[2..4].parse().ok()?;
    let sec: u32 = time_str[4..6].parse().ok()?;

    chrono::NaiveDate::from_ymd_opt(year, month, day)?
        .and_hms_opt(hour, min, sec)?
        .and_local_timezone(Utc)
        .single()
}

/// Create test database and insert real recording metadata
async fn setup_test_database_with_recordings(
    temp_dir: &TempDir,
) -> anyhow::Result<(SqlitePool, Vec<(PathBuf, DateTime<Utc>, f64)>)> {
    let db_path = temp_dir.path().join("test.db");
    let database_url = format!("sqlite://{}", db_path.display());

    let pool = db::init_database(&database_url).await?;

    // Find real recordings
    let recording_files = find_real_recordings()?;
    if recording_files.len() < 2 {
        return Err(anyhow::anyhow!(
            "Need at least 2 real recordings for testing, found {}",
            recording_files.len()
        ));
    }

    let mut inserted_recordings = Vec::new();

    // Insert first 2 recordings into database
    for file_path in recording_files.iter().take(2) {
        let filename = file_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown.mp4");

        let duration = probe_duration_seconds(file_path).unwrap_or(0.0);
        let file_size = fs::metadata(file_path)
            .map(|m| m.len())
            .unwrap_or(0) as i64;

        let start_time = parse_recording_time(filename).unwrap_or_else(Utc::now);
        let end_time = start_time + chrono::Duration::seconds(duration as i64);

        let new_recording = NewRecording {
            camera_id: "test-camera-01".to_string(),
            camera_name: "Test Camera 1".to_string(),
            filename: filename.to_string(),
            file_path: file_path.to_string_lossy().to_string(),
            start_time,
            end_time: Some(end_time),
            created_at: Utc::now(),
            duration_secs: Some(duration as i64),
            file_size_bytes: file_size,
            codec: Some("h264".to_string()),
            resolution: Some("2560x1440".to_string()),
            fps: Some(30),
            status: "active".to_string(),
            indexed_at: Utc::now(),
        };

        // Insert recording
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
        .bind(&new_recording.camera_id)
        .bind(&new_recording.camera_name)
        .bind(&new_recording.filename)
        .bind(&new_recording.file_path)
        .bind(new_recording.start_time)
        .bind(new_recording.end_time)
        .bind(new_recording.created_at)
        .bind(new_recording.duration_secs)
        .bind(new_recording.file_size_bytes)
        .bind(&new_recording.codec)
        .bind(&new_recording.resolution)
        .bind(new_recording.fps)
        .bind(&new_recording.status)
        .bind(new_recording.indexed_at)
        .execute(&pool)
        .await?;

        inserted_recordings.push((file_path.clone(), start_time, duration));
        println!("Inserted recording: {} (duration: {:.2}s)", filename, duration);
    }

    Ok((pool, inserted_recordings))
}

#[tokio::test]
async fn test_export_real_recordings_full_workflow() {
    if !has_ffmpeg() {
        eprintln!("Skipping test: ffmpeg/ffprobe not available");
        return;
    }

    // Setup test database with real recordings
    let temp_dir = TempDir::new().unwrap();
    let (pool, recordings) = match setup_test_database_with_recordings(&temp_dir).await {
        Ok(result) => result,
        Err(e) => {
            eprintln!("Skipping test: {}", e);
            return;
        }
    };

    // Calculate time range for export (use both recordings)
    let first_start = recordings[0].1;
    let last_start = recordings[1].1;
    let last_duration = recordings[1].2 as i64;

    let export_start = first_start;
    let export_end = last_start + chrono::Duration::seconds(last_duration);

    println!(
        "Creating export from {} to {} ({} seconds)",
        export_start,
        export_end,
        (export_end - export_start).num_seconds()
    );

    // Create export job
    let job_id = uuid::Uuid::new_v4().to_string();
    let now = Utc::now();
    let expires_at = now + chrono::Duration::hours(24);

    sqlx::query(
        r#"
        INSERT INTO export_jobs (
            job_id, camera_id, start_time, end_time,
            output_format, resolution, speed_factor,
            status, progress_percent, created_at, expires_at
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&job_id)
    .bind("test-camera-01")
    .bind(export_start)
    .bind(export_end)
    .bind("mp4")
    .bind("1280x720")
    .bind(1.0)
    .bind("queued")
    .bind(0)
    .bind(now)
    .bind(expires_at)
    .execute(&pool)
    .await
    .unwrap();

    // Fetch the job
    let job = sqlx::query_as::<_, ExportJob>(
        "SELECT * FROM export_jobs WHERE job_id = ?"
    )
    .bind(&job_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    println!("Processing export job: {}", job_id);

    // Process the export
    let result = process_export(&pool, &job).await;

    match result {
        Ok(output_path) => {
            println!("Export completed successfully: {}", output_path);

            // Validate output file exists
            let output_file = PathBuf::from(&output_path);
            assert!(
                output_file.exists(),
                "Output file should exist at {}",
                output_path
            );

            // Validate it's a valid video
            let duration = probe_duration_seconds(&output_file)
                .expect("Output should be a valid video file");
            println!("Output video duration: {:.2}s", duration);

            // Duration should be reasonable (at least a few seconds)
            assert!(
                duration > 1.0,
                "Output duration should be at least 1 second, got {:.2}s",
                duration
            );

            // Check file size
            let file_size = fs::metadata(&output_file).unwrap().len();
            println!("Output file size: {} bytes", file_size);
            assert!(file_size > 1024, "Output file should be larger than 1KB");

            // Update job status to completed
            sqlx::query(
                "UPDATE export_jobs SET status = ?, output_path = ?, completed_at = ?, progress_percent = 100 WHERE job_id = ?"
            )
            .bind("completed")
            .bind(&output_path)
            .bind(Utc::now())
            .bind(&job_id)
            .execute(&pool)
            .await
            .unwrap();

            // Verify job is marked as completed
            let updated_job = sqlx::query_as::<_, ExportJob>(
                "SELECT * FROM export_jobs WHERE job_id = ?"
            )
            .bind(&job_id)
            .fetch_one(&pool)
            .await
            .unwrap();

            assert_eq!(updated_job.status, "completed");
            assert_eq!(updated_job.progress_percent, 100);
            assert!(updated_job.output_path.is_some());
            assert!(updated_job.completed_at.is_some());

            println!("✅ Export workflow test passed!");
        }
        Err(e) => {
            panic!("Export processing failed: {}", e);
        }
    }
}
