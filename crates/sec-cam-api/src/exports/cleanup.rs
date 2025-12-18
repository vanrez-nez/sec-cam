use crate::db::models::ExportJob;
use nix::sys::signal::{self, Signal};
use nix::unistd::Pid;
use sqlx::SqlitePool;
use std::path::PathBuf;
use tracing::{error, info, warn};

/// Background cleanup task
pub async fn cleanup_task(pool: SqlitePool) {
    info!("Starting export cleanup task");

    let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(300)); // 5 minutes

    loop {
        interval.tick().await;

        // Run cleanup operations
        if let Err(e) = cleanup_expired_exports(&pool).await {
            error!("Failed to cleanup expired exports: {}", e);
        }

        if let Err(e) = cleanup_orphaned_processes(&pool).await {
            error!("Failed to cleanup orphaned processes: {}", e);
        }
    }
}

/// Remove expired export files and database entries
async fn cleanup_expired_exports(pool: &SqlitePool) -> anyhow::Result<()> {
    let expired_jobs = ExportJob::find_expired(pool).await?;

    if expired_jobs.is_empty() {
        return Ok(());
    }

    info!("Found {} expired export(s) to clean up", expired_jobs.len());

    for job in expired_jobs {
        info!(
            "Cleaning up expired export job {} (expired at {})",
            job.job_id, job.expires_at
        );

        // Delete output directory if it exists
        let output_dir = PathBuf::from("./exports").join(&job.job_id);

        if output_dir.exists() {
            match tokio::fs::remove_dir_all(&output_dir).await {
                Ok(_) => {
                    info!("Deleted export directory: {:?}", output_dir);
                }
                Err(e) => {
                    warn!(
                        "Failed to delete export directory {:?}: {}",
                        output_dir, e
                    );
                }
            }
        }

        // Delete database entry
        match ExportJob::delete(pool, &job.job_id).await {
            Ok(true) => {
                info!("Deleted expired job {} from database", job.job_id);
            }
            Ok(false) => {
                warn!("Job {} not found in database", job.job_id);
            }
            Err(e) => {
                error!("Failed to delete job {} from database: {}", job.job_id, e);
            }
        }
    }

    Ok(())
}

/// Kill orphaned FFmpeg processes and mark jobs as failed
async fn cleanup_orphaned_processes(pool: &SqlitePool) -> anyhow::Result<()> {
    // Find jobs stuck in processing for more than 1 hour
    let stale_jobs = ExportJob::find_stale(pool, 1).await?;

    if stale_jobs.is_empty() {
        return Ok(());
    }

    warn!(
        "Found {} stale processing job(s) to clean up",
        stale_jobs.len()
    );

    for job in stale_jobs {
        warn!(
            "Cleaning up stale job {} (started at {:?})",
            job.job_id, job.started_at
        );

        // Kill FFmpeg process if PID is set
        if let Some(pid) = job.ffmpeg_pid {
            kill_process(pid);
        }

        // Mark job as failed
        if let Err(e) = ExportJob::fail(
            pool,
            &job.job_id,
            "Job timed out and was terminated by cleanup task",
        )
        .await
        {
            error!("Failed to mark stale job {} as failed: {}", job.job_id, e);
        } else {
            info!("Marked stale job {} as failed", job.job_id);
        }
    }

    Ok(())
}

/// Kill a process by PID (SIGTERM, then SIGKILL if needed)
fn kill_process(pid: i64) {
    let pid = Pid::from_raw(pid as i32);

    info!("Attempting to kill process {}", pid);

    // Try SIGTERM first (graceful)
    match signal::kill(pid, Signal::SIGTERM) {
        Ok(_) => {
            info!("Sent SIGTERM to process {}", pid);

            // Wait 2 seconds for graceful shutdown
            std::thread::sleep(std::time::Duration::from_secs(2));

            // Check if process still exists, send SIGKILL if needed
            match signal::kill(pid, Signal::SIGTERM) {
                Ok(_) => {
                    // Process still exists, send SIGKILL
                    warn!("Process {} still alive, sending SIGKILL", pid);
                    if let Err(e) = signal::kill(pid, Signal::SIGKILL) {
                        error!("Failed to SIGKILL process {}: {}", pid, e);
                    } else {
                        info!("Sent SIGKILL to process {}", pid);
                    }
                }
                Err(_) => {
                    // Process no longer exists (ESRCH error expected)
                    info!("Process {} terminated gracefully", pid);
                }
            }
        }
        Err(e) => {
            // Process may already be dead
            warn!("Failed to send SIGTERM to process {}: {}", pid, e);
        }
    }
}

/// Kill a specific export job's FFmpeg process (used for cancellation)
pub async fn kill_export_job(pool: &SqlitePool, job_id: &str) -> anyhow::Result<()> {
    // Get job details
    let job = ExportJob::find_by_job_id(pool, job_id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("Job not found"))?;

    // Kill FFmpeg process if running
    if let Some(pid) = job.ffmpeg_pid {
        kill_process(pid);
    }

    // Update status to cancelled
    ExportJob::update_status(pool, job_id, "cancelled").await?;

    info!("Cancelled export job {}", job_id);

    Ok(())
}
