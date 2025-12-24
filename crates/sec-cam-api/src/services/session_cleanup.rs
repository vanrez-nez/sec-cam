use sqlx::SqlitePool;
use tokio::time::{interval, Duration};
use tracing::{debug, error, info};

pub struct SessionCleanupService {
    pool: SqlitePool,
    cleanup_interval: Duration,
    session_timeout: Duration,
}

impl SessionCleanupService {
    /// Create a new session cleanup service
    pub fn new(pool: SqlitePool) -> Self {
        Self {
            pool,
            cleanup_interval: Duration::from_secs(60),    // Run every 60 seconds
            session_timeout: Duration::from_secs(5 * 60), // 5 minutes
        }
    }

    /// Run the cleanup service loop
    pub async fn run(self) {
        info!(
            interval_secs = self.cleanup_interval.as_secs(),
            timeout_secs = self.session_timeout.as_secs(),
            "Starting WebRTC session cleanup service"
        );

        let mut ticker = interval(self.cleanup_interval);

        loop {
            ticker.tick().await;

            if let Err(e) = self.cleanup_stale_sessions().await {
                error!(error = %e, "Failed to cleanup stale sessions");
            }
        }
    }

    /// Delete sessions that haven't had activity for longer than the timeout
    async fn cleanup_stale_sessions(&self) -> anyhow::Result<()> {
        let timeout_secs = self.session_timeout.as_secs() as i64;

        let result = sqlx::query(
            r#"
            DELETE FROM stream_sessions
            WHERE ended_at IS NULL
              AND datetime(last_activity, '+' || ? || ' seconds') < datetime('now')
            "#,
        )
        .bind(timeout_secs)
        .execute(&self.pool)
        .await?;

        let deleted = result.rows_affected();
        if deleted > 0 {
            debug!(deleted_sessions = deleted, "Cleaned up stale WebRTC sessions");
        }

        Ok(())
    }
}

/// Start the session cleanup service (convenience function)
pub fn start_session_cleanup_service(pool: SqlitePool) {
    tokio::spawn(async move {
        SessionCleanupService::new(pool).run().await;
    });
}
