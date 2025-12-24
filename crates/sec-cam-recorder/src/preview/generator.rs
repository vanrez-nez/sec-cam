use sec_cam_common::config::schema::CameraConfig;
use std::path::PathBuf;
use std::process::Stdio;
use tokio::process::Command;
use tokio::time::{interval, Duration};
use tokio_util::sync::CancellationToken;
use tracing::{debug, error, info};

pub struct PreviewGenerator {
    camera_config: CameraConfig,
    preview_dir: PathBuf,
    shutdown_token: CancellationToken,
}

impl PreviewGenerator {
    pub fn new(
        camera_config: CameraConfig,
        preview_base_dir: PathBuf,
        shutdown_token: CancellationToken,
    ) -> Self {
        let preview_dir = preview_base_dir.join(&camera_config.id);

        Self {
            camera_config,
            preview_dir,
            shutdown_token,
        }
    }

    /// Start preview generation loop
    pub async fn run(&self) -> sec_cam_common::Result<()> {
        if !self.camera_config.preview.enabled {
            info!(
                camera = %self.camera_config.id,
                "Preview generation disabled"
            );
            return Ok(());
        }

        if self.camera_config.preview.mode != "static" {
            info!(
                camera = %self.camera_config.id,
                mode = %self.camera_config.preview.mode,
                "Preview mode not static, skipping generator"
            );
            return Ok(());
        }

        // Create preview directory
        tokio::fs::create_dir_all(&self.preview_dir).await.map_err(|e| {
            sec_cam_common::SecCamError::DirectoryCreationFailed {
                path: self.preview_dir.display().to_string(),
                reason: e.to_string(),
            }
        })?;

        // Parse interval
        let interval_duration = self.camera_config.preview.parse_interval()?;

        info!(
            camera = %self.camera_config.id,
            interval = ?interval_duration,
            resolution = %self.camera_config.preview.resolution,
            "Starting preview generation"
        );

        let mut ticker = interval(interval_duration);

        loop {
            tokio::select! {
                _ = ticker.tick() => {
                    if let Err(e) = self.generate_snapshot().await {
                        error!(
                            camera = %self.camera_config.id,
                            error = %e,
                            "Failed to generate preview snapshot"
                        );
                    }
                }
                _ = self.shutdown_token.cancelled() => {
                    info!(
                        camera = %self.camera_config.id,
                        "Preview generator shutting down"
                    );
                    break;
                }
            }
        }

        Ok(())
    }

    /// Generate a single snapshot
    async fn generate_snapshot(&self) -> sec_cam_common::Result<()> {
        let (width, height) = self.camera_config.preview.parse_resolution()?;
        let output_path = self.preview_dir.join("preview.jpg");
        let temp_path = self.preview_dir.join("preview.tmp.jpg");

        // Build RTSP URL with credentials
        let rtsp_url = if !self.camera_config.username.is_empty() {
            format!(
                "rtsp://{}:{}@{}",
                self.camera_config.username,
                self.camera_config.password,
                self.camera_config.rtsp_url.trim_start_matches("rtsp://")
            )
        } else {
            self.camera_config.rtsp_url.clone()
        };

        debug!(
            camera = %self.camera_config.id,
            output = %output_path.display(),
            "Generating preview snapshot"
        );

        // FFmpeg command to capture single frame
        let mut cmd = Command::new("ffmpeg");
        cmd.arg("-y") // Overwrite output file
            .arg("-rtsp_transport")
            .arg("tcp")
            .arg("-i")
            .arg(&rtsp_url)
            .arg("-frames:v")
            .arg("1") // Capture only 1 frame
            .arg("-vf")
            .arg(format!("scale={}:{}", width, height)) // Resize
            .arg("-q:v")
            .arg(Self::quality_to_qscale(self.camera_config.preview.quality))
            .arg(temp_path.to_str().unwrap())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .stdin(Stdio::null());

        // Execute with timeout (10 seconds should be enough for single frame)
        let output = tokio::time::timeout(Duration::from_secs(10), cmd.output())
            .await
            .map_err(|_| sec_cam_common::SecCamError::PreviewGenerationFailed {
                camera: self.camera_config.id.clone(),
                details: "FFmpeg timeout".to_string(),
            })?
            .map_err(|e| sec_cam_common::SecCamError::PreviewGenerationFailed {
                camera: self.camera_config.id.clone(),
                details: format!("Failed to execute FFmpeg: {}", e),
            })?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(sec_cam_common::SecCamError::PreviewGenerationFailed {
                camera: self.camera_config.id.clone(),
                details: format!("FFmpeg failed: {}", stderr),
            });
        }

        // Atomically move temp file to final location
        tokio::fs::rename(&temp_path, &output_path)
            .await
            .map_err(|e| sec_cam_common::SecCamError::FileOperationFailed {
                operation: "rename".to_string(),
                path: output_path.display().to_string(),
                reason: e.to_string(),
            })?;

        debug!(
            camera = %self.camera_config.id,
            "Preview snapshot generated successfully"
        );

        Ok(())
    }

    /// Convert quality (0-100) to FFmpeg qscale (2-31, lower is better)
    fn quality_to_qscale(quality: u8) -> String {
        // Map 100->2 (best), 0->31 (worst)
        let qscale = 31 - ((quality as f32 / 100.0) * 29.0) as u8;
        qscale.to_string()
    }
}
