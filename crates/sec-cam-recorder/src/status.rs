use chrono::Utc;
use sec_cam_common::config::schema::CameraConfig;
use sqlx::SqlitePool;
use tracing::warn;

/// Camera status tracker for updating database
pub struct StatusTracker {
    pool: SqlitePool,
}

impl StatusTracker {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    /// Update camera status as online (connected and working)
    pub async fn set_online(&self, camera: &CameraConfig) {
        if let Err(e) = self
            .upsert_status(camera, "online", None, Some(Utc::now()))
            .await
        {
            warn!(
                camera = %camera.id,
                error = %e,
                "Failed to update camera status to online"
            );
        }
    }

    /// Update camera status as offline (disconnected or not working)
    pub async fn set_offline(&self, camera: &CameraConfig) {
        if let Err(e) = self
            .upsert_status(camera, "offline", None, None)
            .await
        {
            warn!(
                camera = %camera.id,
                error = %e,
                "Failed to update camera status to offline"
            );
        }
    }

    /// Send heartbeat (update last_heartbeat timestamp)
    pub async fn heartbeat(&self, camera: &CameraConfig) {
        if let Err(e) = sqlx::query(
            "UPDATE camera_status SET last_heartbeat = ?, updated_at = ? WHERE camera_id = ?",
        )
        .bind(Utc::now())
        .bind(Utc::now())
        .bind(&camera.id)
        .execute(&self.pool)
        .await
        {
            warn!(
                camera = %camera.id,
                error = %e,
                "Failed to send heartbeat"
            );
        }
    }

    /// Internal upsert method
    async fn upsert_status(
        &self,
        camera: &CameraConfig,
        recording_state: &str,
        error_message: Option<String>,
        last_heartbeat: Option<chrono::DateTime<Utc>>,
    ) -> sqlx::Result<()> {
        sqlx::query(
            r#"
            INSERT INTO camera_status (
                camera_id, camera_name, enabled, recording_state,
                last_heartbeat, error_message, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(camera_id) DO UPDATE SET
                camera_name = excluded.camera_name,
                enabled = excluded.enabled,
                recording_state = excluded.recording_state,
                last_heartbeat = excluded.last_heartbeat,
                error_message = excluded.error_message,
                updated_at = excluded.updated_at
            "#,
        )
        .bind(&camera.id)
        .bind(&camera.name)
        .bind(camera.enabled)
        .bind(recording_state)
        .bind(last_heartbeat)
        .bind(error_message)
        .bind(Utc::now())
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
