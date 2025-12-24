use chrono::Utc;
use parking_lot::RwLock;
use sec_cam_common::config::schema::AppConfig;
use sqlx::SqlitePool;
use std::sync::Arc;
use tokio::time::Duration;
use tracing::{info, warn};

use super::icmp_probe::icmp_ping;

pub struct PingService {
    pool: SqlitePool,
    config: Arc<RwLock<AppConfig>>,
}

impl PingService {
    pub fn new(pool: SqlitePool, config: Arc<RwLock<AppConfig>>) -> Self {
        Self { pool, config }
    }

    /// Update connection status in database
    async fn update_connection_status(
        &self,
        camera_id: &str,
        camera_name: &str,
        is_online: bool,
    ) {
        let status_str = if is_online { "online" } else { "offline" };
        let now = Utc::now();

        if let Err(e) = sqlx::query(
            r#"
            INSERT INTO camera_status (
                camera_id, camera_name, enabled, recording_state,
                connection_status, last_ping, updated_at
            ) VALUES (?, ?, 1, 'idle', ?, ?, ?)
            ON CONFLICT(camera_id) DO UPDATE SET
                connection_status = excluded.connection_status,
                last_ping = excluded.last_ping,
                updated_at = excluded.updated_at
            "#,
        )
        .bind(camera_id)
        .bind(camera_name)
        .bind(status_str)
        .bind(now)
        .bind(now)
        .execute(&self.pool)
        .await
        {
            warn!(
                camera = %camera_id,
                error = %e,
                "Failed to update connection status"
            );
        }
    }

    /// Run ping loop for a single camera
    async fn ping_loop(&self, camera_id: String) {
        loop {
            let (rtsp_url, camera_name, probe_interval, probe_timeout, enabled) = {
                let cfg = self.config.read();
                let camera = cfg.cameras.iter().find(|c| c.id == camera_id);

                match camera {
                    Some(cam) => (
                        cam.rtsp_url.clone(),
                        cam.name.clone(),
                        cfg.global.camera_probe_interval_secs,
                        cfg.global.camera_probe_timeout_secs,
                        cam.enabled,
                    ),
                    None => {
                        // Camera removed from config, exit loop
                        info!(camera = %camera_id, "Camera no longer in config, stopping ping loop");
                        return;
                    }
                }
            };

            // Only ping if camera is enabled
            if enabled {
                let is_online = icmp_ping(&rtsp_url, probe_timeout).await;
                self.update_connection_status(&camera_id, &camera_name, is_online).await;
            }

            // Wait for next interval
            tokio::time::sleep(Duration::from_secs(probe_interval)).await;
        }
    }

    /// Start ping service for all cameras
    pub async fn start(self: Arc<Self>) {
        info!("Starting camera ping service");

        let camera_ids: Vec<String> = {
            let cfg = self.config.read();
            cfg.cameras.iter().map(|c| c.id.clone()).collect()
        };

        // Spawn a task for each camera
        for camera_id in camera_ids {
            let service = Arc::clone(&self);
            let id = camera_id.clone();

            tokio::spawn(async move {
                service.ping_loop(id).await;
            });
        }

        info!("Camera ping service started for {} cameras", self.config.read().cameras.len());
    }
}

/// Start the ping service (convenience function)
pub fn start_ping_service(
    pool: SqlitePool,
    config: Arc<RwLock<AppConfig>>,
) -> Arc<PingService> {
    let service = Arc::new(PingService::new(pool, config));
    let service_clone = Arc::clone(&service);

    tokio::spawn(async move {
        service_clone.start().await;
    });

    service
}
