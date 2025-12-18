use crate::db::models::{ExportJob, Recording};
use chrono::{DateTime, Utc};
use sqlx::SqlitePool;
use std::path::PathBuf;
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use tracing::{debug, error, info, warn};

/// Process an export job from start to finish
pub async fn process_export(pool: &SqlitePool, job: &ExportJob) -> anyhow::Result<String> {
    info!(
        "Processing export: camera={}, range={}..{}, format={}, resolution={:?}, speed={}x",
        job.camera_id, job.start_time, job.end_time, job.output_format, job.resolution, job.speed_factor
    );

    // Find recordings that overlap with the requested time range
    let recordings = find_recordings_in_range(
        pool,
        &job.camera_id,
        job.start_time,
        job.end_time,
    )
    .await?;

    if recordings.is_empty() {
        return Err(anyhow::anyhow!(
            "No recordings found for camera {} in time range {} to {}",
            job.camera_id,
            job.start_time,
            job.end_time
        ));
    }

    info!(
        "Found {} recording(s) to process for job {}",
        recordings.len(),
        job.job_id
    );

    // Create output directory
    let output_dir = PathBuf::from("./exports").join(&job.job_id);
    tokio::fs::create_dir_all(&output_dir).await?;

    // Build output path
    let output_filename = format!("export.{}", job.output_format);
    let output_path = output_dir.join(&output_filename);

    // Calculate total duration for progress tracking
    let total_duration_secs = (job.end_time - job.start_time).num_seconds();

    // Execute FFmpeg based on number of segments
    if recordings.len() == 1 {
        // Single segment export
        execute_single_segment_export(
            pool,
            job,
            &recordings[0],
            &output_path,
            total_duration_secs,
        )
        .await?;
    } else {
        // Multi-segment export (concat)
        execute_multi_segment_export(
            pool,
            job,
            &recordings,
            &output_path,
            &output_dir,
            total_duration_secs,
        )
        .await?;
    }

    Ok(output_path.to_string_lossy().to_string())
}

/// Find recordings that overlap with the given time range
async fn find_recordings_in_range(
    pool: &SqlitePool,
    camera_id: &str,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
) -> sqlx::Result<Vec<Recording>> {
    sqlx::query_as::<_, Recording>(
        r#"
        SELECT * FROM recordings
        WHERE camera_id = ?
          AND status = 'active'
          AND start_time <= ?
          AND (end_time IS NULL OR end_time >= ?)
        ORDER BY start_time ASC
        "#,
    )
    .bind(camera_id)
    .bind(end)
    .bind(start)
    .fetch_all(pool)
    .await
}

/// Execute single-segment export (one recording file)
async fn execute_single_segment_export(
    pool: &SqlitePool,
    job: &ExportJob,
    recording: &Recording,
    output_path: &PathBuf,
    total_duration_secs: i64,
) -> anyhow::Result<()> {
    info!("Executing single-segment export for job {}", job.job_id);

    // Calculate offset from start of recording
    let offset_secs = if recording.start_time < job.start_time {
        (job.start_time - recording.start_time).num_seconds()
    } else {
        0
    };

    // Build FFmpeg command
    let mut cmd = Command::new("ffmpeg");
    cmd.arg("-y") // Overwrite output file
        .arg("-ss")
        .arg(format!("{}", offset_secs))
        .arg("-i")
        .arg(&recording.file_path)
        .arg("-t")
        .arg(format!("{}", total_duration_secs));

    // Build video filter chain
    let mut vf_parts = Vec::new();

    // Resolution scaling
    if let Some(ref resolution) = job.resolution {
        vf_parts.push(format!("scale={}", resolution));
    }

    // Speed adjustment via setpts
    if (job.speed_factor - 1.0).abs() > 0.01 {
        let pts_factor = 1.0 / job.speed_factor;
        vf_parts.push(format!("setpts={}*PTS", pts_factor));
    }

    if !vf_parts.is_empty() {
        cmd.arg("-vf").arg(vf_parts.join(","));
    }

    // Audio speed adjustment
    if (job.speed_factor - 1.0).abs() > 0.01 {
        // FFmpeg atempo filter supports range 0.5-2.0, chain multiple for wider range
        let atempo_filters = build_atempo_chain(job.speed_factor);
        cmd.arg("-filter:a").arg(atempo_filters);
    }

    // Codec settings - optimize based on processing needed
    let needs_video_processing = !vf_parts.is_empty();
    let needs_audio_processing = (job.speed_factor - 1.0).abs() > 0.01;

    if needs_video_processing {
        // Need to re-encode video - try hardware acceleration first
        if let Some(hw_encoder) = detect_hardware_encoder() {
            info!("Using hardware encoder: {}", hw_encoder);
            cmd.arg("-c:v").arg(hw_encoder);
        } else {
            // Fallback to software encoding with ultrafast preset
            info!("Using software encoder (libx264) with ultrafast preset");
            cmd.arg("-c:v")
                .arg("libx264")
                .arg("-preset")
                .arg("ultrafast")
                .arg("-crf")
                .arg("23");
        }
    } else {
        // No video processing needed - use stream copy for maximum speed
        info!("Using video stream copy (no re-encoding)");
        cmd.arg("-c:v").arg("copy");
    }

    // Audio: copy if no speed change, otherwise re-encode
    if needs_audio_processing {
        cmd.arg("-c:a").arg("aac").arg("-b:a").arg("128k");
    } else {
        cmd.arg("-c:a").arg("copy");
    }

    // MP4 optimization for web streaming
    if job.output_format == "mp4" {
        cmd.arg("-movflags").arg("+faststart");
    }

    // Progress output
    cmd.arg("-progress").arg("pipe:1");

    // Output path
    cmd.arg(output_path.to_str().unwrap());

    // Execute with progress tracking
    execute_ffmpeg_with_progress(pool, job, cmd, total_duration_secs).await
}

/// Execute multi-segment export (multiple recording files with concat)
async fn execute_multi_segment_export(
    pool: &SqlitePool,
    job: &ExportJob,
    recordings: &[Recording],
    output_path: &PathBuf,
    output_dir: &PathBuf,
    total_duration_secs: i64,
) -> anyhow::Result<()> {
    info!(
        "Executing multi-segment export for job {} ({} segments)",
        job.job_id,
        recordings.len()
    );

    // Create concat file listing all input files
    let concat_path = output_dir.join("concat.txt");
    let mut concat_content = String::new();

    for recording in recordings {
        concat_content.push_str(&format!(
            "file '{}'\n",
            std::fs::canonicalize(&recording.file_path)?
                .to_string_lossy()
                .replace('\'', "'\\''") // Escape single quotes
        ));
    }

    tokio::fs::write(&concat_path, concat_content).await?;

    // Calculate offset from start of first recording
    let first_recording = &recordings[0];
    let offset_secs = if first_recording.start_time < job.start_time {
        (job.start_time - first_recording.start_time).num_seconds()
    } else {
        0
    };

    // Build FFmpeg command
    let mut cmd = Command::new("ffmpeg");
    cmd.arg("-y") // Overwrite output file
        .arg("-f")
        .arg("concat")
        .arg("-safe")
        .arg("0")
        .arg("-i")
        .arg(concat_path.to_str().unwrap())
        .arg("-ss")
        .arg(format!("{}", offset_secs))
        .arg("-t")
        .arg(format!("{}", total_duration_secs));

    // Build video filter chain
    let mut vf_parts = Vec::new();

    // Resolution scaling
    if let Some(ref resolution) = job.resolution {
        vf_parts.push(format!("scale={}", resolution));
    }

    // Speed adjustment
    if (job.speed_factor - 1.0).abs() > 0.01 {
        let pts_factor = 1.0 / job.speed_factor;
        vf_parts.push(format!("setpts={}*PTS", pts_factor));
    }

    if !vf_parts.is_empty() {
        cmd.arg("-vf").arg(vf_parts.join(","));
    }

    // Audio speed adjustment
    if (job.speed_factor - 1.0).abs() > 0.01 {
        let atempo_filters = build_atempo_chain(job.speed_factor);
        cmd.arg("-filter:a").arg(atempo_filters);
    }

    // Codec settings - optimize based on processing needed
    let needs_video_processing = !vf_parts.is_empty();
    let needs_audio_processing = (job.speed_factor - 1.0).abs() > 0.01;

    if needs_video_processing {
        // Need to re-encode video - try hardware acceleration first
        if let Some(hw_encoder) = detect_hardware_encoder() {
            info!("Using hardware encoder: {}", hw_encoder);
            cmd.arg("-c:v").arg(hw_encoder);
        } else {
            // Fallback to software encoding with ultrafast preset
            info!("Using software encoder (libx264) with ultrafast preset");
            cmd.arg("-c:v")
                .arg("libx264")
                .arg("-preset")
                .arg("ultrafast")
                .arg("-crf")
                .arg("23");
        }
    } else {
        // No video processing needed - use stream copy for maximum speed
        info!("Using video stream copy (no re-encoding)");
        cmd.arg("-c:v").arg("copy");
    }

    // Audio: copy if no speed change, otherwise re-encode
    if needs_audio_processing {
        cmd.arg("-c:a").arg("aac").arg("-b:a").arg("128k");
    } else {
        cmd.arg("-c:a").arg("copy");
    }

    // MP4 optimization for web streaming
    if job.output_format == "mp4" {
        cmd.arg("-movflags").arg("+faststart");
    }

    // Progress output
    cmd.arg("-progress").arg("pipe:1");

    // Output path
    cmd.arg(output_path.to_str().unwrap());

    // Execute with progress tracking
    execute_ffmpeg_with_progress(pool, job, cmd, total_duration_secs).await?;

    // Clean up concat file
    if let Err(e) = tokio::fs::remove_file(&concat_path).await {
        warn!("Failed to remove concat file: {}", e);
    }

    Ok(())
}

/// Detect available hardware encoder
fn detect_hardware_encoder() -> Option<String> {
    // Try VideoToolbox (macOS)
    if check_encoder_available("h264_videotoolbox") {
        return Some("h264_videotoolbox".to_string());
    }

    // Try NVENC (NVIDIA GPUs)
    if check_encoder_available("h264_nvenc") {
        return Some("h264_nvenc".to_string());
    }

    // Try QSV (Intel Quick Sync)
    if check_encoder_available("h264_qsv") {
        return Some("h264_qsv".to_string());
    }

    // Try VA-API (Linux)
    if check_encoder_available("h264_vaapi") {
        return Some("h264_vaapi".to_string());
    }

    // No hardware encoder available
    None
}

/// Check if a specific encoder is available and actually works
fn check_encoder_available(encoder: &str) -> bool {
    // Try to actually encode a test frame to verify it works
    let result = std::process::Command::new("ffmpeg")
        .args([
            "-f", "lavfi",
            "-i", "color=c=black:s=32x32:d=0.1",
            "-c:v", encoder,
            "-f", "null",
            "-"
        ])
        .output()
        .ok()
        .map(|output| output.status.success())
        .unwrap_or(false);

    if result {
        debug!("Hardware encoder {} is available and working", encoder);
    } else {
        debug!("Hardware encoder {} is not available or not working", encoder);
    }

    result
}

/// Build atempo filter chain for speed adjustments outside 0.5-2.0 range
fn build_atempo_chain(speed: f64) -> String {
    // atempo supports 0.5-2.0, so we need to chain multiple filters for wider ranges
    if speed >= 0.5 && speed <= 2.0 {
        format!("atempo={}", speed)
    } else if speed < 0.5 {
        // Chain multiple atempo filters (e.g., 0.25 = 0.5 * 0.5)
        let mut filters = Vec::new();
        let mut remaining = speed;

        while remaining < 0.5 {
            filters.push("atempo=0.5".to_string());
            remaining *= 2.0;
        }

        if (remaining - 1.0).abs() > 0.01 {
            filters.push(format!("atempo={}", remaining));
        }

        filters.join(",")
    } else {
        // speed > 2.0
        let mut filters = Vec::new();
        let mut remaining = speed;

        while remaining > 2.0 {
            filters.push("atempo=2.0".to_string());
            remaining /= 2.0;
        }

        if (remaining - 1.0).abs() > 0.01 {
            filters.push(format!("atempo={}", remaining));
        }

        filters.join(",")
    }
}

/// Execute FFmpeg command with progress tracking
async fn execute_ffmpeg_with_progress(
    pool: &SqlitePool,
    job: &ExportJob,
    mut cmd: Command,
    total_duration_secs: i64,
) -> anyhow::Result<()> {
    debug!("FFmpeg command: {:?}", cmd);

    // Spawn FFmpeg process
    let mut child = cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    // Get PID for cancellation support
    if let Some(pid) = child.id() {
        let pid_i64 = pid as i64;
        ExportJob::update_pid(pool, &job.job_id, pid_i64).await?;
        info!("FFmpeg process started with PID {}", pid_i64);
    } else {
        warn!("Could not get PID for FFmpeg process");
    }

    // Spawn task to read stdout for progress
    let job_id = job.job_id.clone();
    let pool_clone = pool.clone();
    let stdout = child.stdout.take().unwrap();

    let progress_task = tokio::spawn(async move {
        let reader = BufReader::new(stdout);
        let mut lines = reader.lines();
        let mut last_update = std::time::Instant::now();

        while let Ok(Some(line)) = lines.next_line().await {
            // Parse progress lines like "out_time_us=1234567"
            if line.starts_with("out_time_us=") {
                if let Some(time_str) = line.strip_prefix("out_time_us=") {
                    if let Ok(time_us) = time_str.parse::<i64>() {
                        let current_secs = time_us / 1_000_000;
                        let progress = if total_duration_secs > 0 {
                            ((current_secs as f64 / total_duration_secs as f64) * 100.0)
                                .min(100.0) as i64
                        } else {
                            0
                        };

                        // Update database every 2 seconds to avoid spam
                        if last_update.elapsed() >= std::time::Duration::from_secs(2) {
                            if let Err(e) =
                                ExportJob::update_progress(&pool_clone, &job_id, progress).await
                            {
                                error!("Failed to update progress: {}", e);
                            }
                            last_update = std::time::Instant::now();
                            debug!("Export progress: {}%", progress);
                        }
                    }
                }
            }
        }
    });

    // Spawn task to read stderr for errors
    let stderr = child.stderr.take().unwrap();
    let stderr_task = tokio::spawn(async move {
        let mut reader = tokio::io::BufReader::new(stderr);
        let mut line = String::new();
        let mut error_lines = Vec::new();

        while let Ok(n) = reader.read_line(&mut line).await {
            if n == 0 {
                break;
            }
            // Collect error lines
            if line.contains("Error") || line.contains("error") {
                error_lines.push(line.clone());
            }
            line.clear();
        }

        error_lines
    });

    // Wait for FFmpeg to complete
    let status = child.wait().await?;

    // Wait for progress task to finish
    let _ = progress_task.await;

    // Get stderr output
    let stderr_output = stderr_task.await.unwrap_or_default();

    if !status.success() {
        let error_msg = if !stderr_output.is_empty() {
            stderr_output.join("\n")
        } else {
            format!("FFmpeg exited with status {}", status)
        };

        return Err(anyhow::anyhow!("FFmpeg failed: {}", error_msg));
    }

    info!("FFmpeg processing completed successfully");

    Ok(())
}
