use super::{HealthMonitor, RtspStream};
use sec_cam_common::config::ReconnectConfig;
use std::time::Duration;
use tokio::process::Child;
use tokio_util::sync::CancellationToken;
use tracing::{error, info, warn};

const STABLE_DURATION: Duration = Duration::from_secs(10);
const HEALTH_CHECK_TIMEOUT: Duration = Duration::from_secs(60); // Force restart if no exit after 60s of disconnect

/// Camera monitor that manages reconnection logic
pub struct CameraMonitor {
    stream: RtspStream,
    health_monitor: HealthMonitor,
    reconnect_config: ReconnectConfig,
    shutdown_token: CancellationToken,
    camera_id: String,
}

impl CameraMonitor {
    pub fn new(
        stream: RtspStream,
        health_monitor: HealthMonitor,
        reconnect_config: ReconnectConfig,
        shutdown_token: CancellationToken,
    ) -> Self {
        let camera_id = stream.camera_id().to_string();
        Self {
            stream,
            health_monitor,
            reconnect_config,
            shutdown_token,
            camera_id,
        }
    }

    /// Main monitoring loop
    pub async fn run(mut self) -> crate::Result<()> {
        let mut attempt = 0;

        loop {
            // Check shutdown before attempting
            if self.shutdown_token.is_cancelled() {
                info!(camera = %self.camera_id, "Shutdown requested before start attempt");
                return Ok(());
            }

            attempt += 1;

            // Check health before attempt
            if !self.health_monitor.can_retry() {
                error!(
                    camera = %self.camera_id,
                    "Max reconnection attempts exceeded"
                );
                return Err(crate::SecCamError::MaxRestartsExceeded(
                    self.camera_id.clone(),
                ));
            }

            // Log attempt
            info!(camera = %self.camera_id, attempt, "Starting camera");

            // Attempt to start stream
            match self.stream.start().await {
                Ok(_) => {
                    info!(camera = %self.camera_id, "Camera started successfully");

                    // Get child process
                    let child = match self.stream.get_child_mut() {
                        Some(c) => c,
                        None => {
                            warn!(
                                camera = %self.camera_id,
                                "No child process after successful start"
                            );
                            continue;
                        }
                    };

                    // Wait for stability
                    let stable = tokio::select! {
                        result = wait_for_stability_window(child) => result,
                        _ = self.shutdown_token.cancelled() => {
                            info!(
                                camera = %self.camera_id,
                                "Shutdown during stability check"
                            );
                            let _ = self.stream.stop().await;
                            return Ok(());
                        }
                    };

                    if stable {
                        info!(
                            camera = %self.camera_id,
                            "Connection stable, resetting retry counter"
                        );
                        self.health_monitor.record_success();
                        attempt = 0; // Reset local attempt counter
                    }

                    // Monitor process until exit, timeout, or shutdown
                    tokio::select! {
                        status = child.wait() => {
                            match status {
                                Ok(exit_status) => {
                                    if RtspStream::is_recoverable_exit(&exit_status) {
                                        warn!(
                                            camera = %self.camera_id,
                                            code = ?exit_status.code(),
                                            "FFmpeg process exited, will retry"
                                        );
                                    } else {
                                        info!(
                                            camera = %self.camera_id,
                                            "Graceful exit, stopping"
                                        );
                                        return Ok(());
                                    }
                                }
                                Err(e) => {
                                    error!(
                                        camera = %self.camera_id,
                                        error = %e,
                                        "Error waiting for process"
                                    );
                                }
                            }
                        }
                        _ = tokio::time::sleep(HEALTH_CHECK_TIMEOUT) => {
                            // Health check timeout - FFmpeg might be stuck on dead connection
                            warn!(
                                camera = %self.camera_id,
                                "Health check timeout - FFmpeg may be stuck, forcing restart"
                            );
                            // Force kill the stuck process
                            let _ = self.stream.stop().await;
                            // Continue to retry loop
                        }
                        _ = self.shutdown_token.cancelled() => {
                            info!(
                                camera = %self.camera_id,
                                "Shutdown requested during monitoring"
                            );
                            let _ = self.stream.stop().await;
                            return Ok(());
                        }
                    }
                }
                Err(e) if e.is_recoverable() => {
                    warn!(
                        camera = %self.camera_id,
                        error = %e,
                        "Recoverable error, will retry"
                    );
                }
                Err(e) => {
                    error!(
                        camera = %self.camera_id,
                        error = %e,
                        "Fatal error, cannot retry"
                    );
                    return Err(e);
                }
            }

            // Record restart attempt
            if let Err(e) = self.health_monitor.record_restart(&self.camera_id) {
                return Err(e);
            }

            // Calculate backoff delay
            let delay = self.calculate_backoff_delay(attempt);
            info!(
                camera = %self.camera_id,
                delay_secs = delay.as_secs(),
                "Waiting before retry"
            );

            // Sleep with cancellation
            if self.sleep_with_cancellation(delay).await.is_err() {
                info!(
                    camera = %self.camera_id,
                    "Shutdown during backoff delay"
                );
                return Ok(());
            }
        }
    }

    /// Calculate exponential backoff delay
    fn calculate_backoff_delay(&self, attempt: usize) -> Duration {
        if attempt <= 1 {
            return Duration::from_secs(0);
        }

        let base = self.reconnect_config.initial_delay_secs as f64;
        let multiplier = self.reconnect_config.backoff_multiplier;
        let max = self.reconnect_config.max_delay_secs;

        // Calculate: initial * (multiplier ^ (attempt - 2))
        let exponent = (attempt - 2) as u32;
        let delay_secs = (base * multiplier.powi(exponent as i32)).min(max as f64);

        Duration::from_secs(delay_secs as u64)
    }

    /// Sleep with cancellation support
    async fn sleep_with_cancellation(&self, duration: Duration) -> crate::Result<()> {
        tokio::select! {
            _ = tokio::time::sleep(duration) => Ok(()),
            _ = self.shutdown_token.cancelled() => {
                Err(crate::SecCamError::ShutdownInProgress)
            }
        }
    }
}

/// Wait for connection stability window (standalone function to avoid borrowing issues)
async fn wait_for_stability_window(child: &mut Child) -> bool {
    tokio::select! {
        _ = tokio::time::sleep(STABLE_DURATION) => {
            // Reached stability window, check if still running
            match child.try_wait() {
                Ok(None) => true,   // Still running, stable!
                _ => false,         // Exited during window
            }
        }
        _ = child.wait() => {
            // Exited before stability
            false
        }
    }
}
