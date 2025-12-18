use crate::db::models::{ExportJob, ExportStatus};
use crate::exports::processor;
use sqlx::SqlitePool;
use tokio::sync::broadcast;
use tracing::{error, info, warn};

/// Notification sent to workers when a new job is available
#[derive(Debug, Clone)]
pub struct JobNotification {
    pub job_id: String,
}

/// Worker pool managing export job processing
#[derive(Clone)]
pub struct WorkerPool {
    job_tx: broadcast::Sender<JobNotification>,
}

impl WorkerPool {
    /// Get a sender to notify workers of new jobs
    pub fn sender(&self) -> broadcast::Sender<JobNotification> {
        self.job_tx.clone()
    }

    /// Notify workers that a new job is available
    pub async fn notify_job(&self, job_id: String) {
        // Ignore error if no receivers (workers will poll anyway)
        let _ = self.job_tx.send(JobNotification { job_id });
    }
}

/// Start the worker pool with the specified number of workers
pub async fn start_worker_pool(pool: SqlitePool, max_workers: usize) -> WorkerPool {
    let (job_tx, _) = broadcast::channel::<JobNotification>(100);

    info!("Starting export worker pool with {} workers", max_workers);

    // Spawn worker tasks
    for worker_id in 0..max_workers {
        let pool_clone = pool.clone();
        let rx = job_tx.subscribe();

        tokio::spawn(async move {
            worker_task(worker_id, pool_clone, rx).await;
        });
    }

    // Spawn cleanup task
    tokio::spawn(super::cleanup::cleanup_task(pool.clone()));

    WorkerPool { job_tx }
}

/// Worker task that processes export jobs
async fn worker_task(worker_id: usize, pool: SqlitePool, mut rx: broadcast::Receiver<JobNotification>) {
    info!("Worker {} started", worker_id);

    loop {
        // Wait for notification or timeout (30s polling fallback)
        let timeout = tokio::time::Duration::from_secs(30);

        tokio::select! {
            notification = rx.recv() => {
                match notification {
                    Ok(_) => {
                        // Notification received, try to claim a job
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => {
                        // Channel lagged, continue to process
                        warn!("Worker {} lagged behind, catching up", worker_id);
                    }
                    Err(broadcast::error::RecvError::Closed) => {
                        warn!("Worker {} channel closed, exiting", worker_id);
                        break;
                    }
                }
            }
            _ = tokio::time::sleep(timeout) => {
                // Timeout, try to claim a job anyway (polling fallback)
            }
        }

        // Try to claim the next pending job
        match claim_next_job(&pool).await {
            Ok(Some(job)) => {
                info!(
                    "Worker {} claimed job {} for camera {}",
                    worker_id, job.job_id, job.camera_id
                );

                // Process the job
                if let Err(e) = process_job(&pool, &job).await {
                    error!("Worker {} failed to process job {}: {}", worker_id, job.job_id, e);

                    // Mark job as failed
                    if let Err(fail_err) = ExportJob::fail(&pool, &job.job_id, &e.to_string()).await
                    {
                        error!(
                            "Worker {} failed to mark job {} as failed: {}",
                            worker_id, job.job_id, fail_err
                        );
                    }
                }
            }
            Ok(None) => {
                // No jobs available, continue waiting
            }
            Err(e) => {
                error!("Worker {} error claiming job: {}", worker_id, e);
                // Brief sleep to avoid tight loop on persistent errors
                tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
            }
        }
    }

    info!("Worker {} exiting", worker_id);
}

/// Atomically claim the next pending job
async fn claim_next_job(pool: &SqlitePool) -> sqlx::Result<Option<ExportJob>> {
    // Start a transaction for atomic claim
    let mut tx = pool.begin().await?;

    // Find the oldest pending job
    let job: Option<ExportJob> = sqlx::query_as(
        r#"
        SELECT * FROM export_jobs
        WHERE status = 'pending'
        ORDER BY created_at ASC
        LIMIT 1
        "#,
    )
    .fetch_optional(&mut *tx)
    .await?;

    if let Some(job) = job {
        // Update status to queued
        let now = chrono::Utc::now();
        sqlx::query(
            r#"
            UPDATE export_jobs
            SET status = 'queued', started_at = ?
            WHERE job_id = ?
            "#,
        )
        .bind(now)
        .bind(&job.job_id)
        .execute(&mut *tx)
        .await?;

        // Commit transaction
        tx.commit().await?;

        // Re-fetch the updated job
        let updated_job = ExportJob::find_by_job_id(pool, &job.job_id).await?;

        Ok(updated_job)
    } else {
        // No pending jobs, rollback transaction
        tx.rollback().await?;
        Ok(None)
    }
}

/// Process a claimed export job
async fn process_job(pool: &SqlitePool, job: &ExportJob) -> anyhow::Result<()> {
    info!("Processing export job {}", job.job_id);

    // Update status to processing
    ExportJob::update_status(pool, &job.job_id, ExportStatus::Processing.as_str()).await?;

    // Process the export using the processor module
    let output_path = processor::process_export(pool, job).await?;

    // Get file size
    let metadata = tokio::fs::metadata(&output_path).await?;
    let file_size = metadata.len() as i64;

    // Mark as completed
    ExportJob::complete(pool, &job.job_id, &output_path, file_size).await?;

    info!(
        "Completed export job {} -> {} ({} bytes)",
        job.job_id, output_path, file_size
    );

    Ok(())
}
