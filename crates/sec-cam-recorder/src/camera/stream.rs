use sec_cam_common::config::{CameraConfig, SplitMethod};
use sec_cam_common::PathGenerator;
use chrono::Utc;
use std::path::PathBuf;
use std::process::Stdio;
use tokio::process::{Child, Command};
use tokio::io::{AsyncBufReadExt, BufReader};
use tracing::{debug, error, info, warn};

/// Manages FFmpeg process for RTSP stream recording
pub struct RtspStream {
    camera_config: CameraConfig,
    path_generator: PathGenerator,
    ffmpeg_process: Option<Child>,
    output_pattern: PathBuf,
}

impl RtspStream {
    pub fn new(camera_config: CameraConfig, path_generator: PathGenerator) -> Self {
        Self {
            camera_config,
            path_generator,
            ffmpeg_process: None,
            output_pattern: PathBuf::new(),
        }
    }

    /// Start FFmpeg recording process
    pub async fn start(&mut self) -> crate::Result<()> {
        if self.ffmpeg_process.is_some() {
            warn!(
                camera = %self.camera_config.id,
                "Stream already running, stopping first"
            );
            self.stop().await?;
        }

        // Generate output pattern for this recording session
        let timestamp = Utc::now();
        let base_path = self
            .path_generator
            .generate_filepath(&self.camera_config.name, timestamp)?;

        // Remove extension and add pattern for segmented files
        self.output_pattern = base_path.with_extension("");
        let output_pattern_str = format!("{}_%03d.mp4", self.output_pattern.display());

        info!(
            camera = %self.camera_config.id,
            output_pattern = %output_pattern_str,
            "Starting FFmpeg recording"
        );

        // Build RTSP URL with credentials
        let rtsp_url = if !self.camera_config.username.is_empty() {
            format!(
                "rtsp://{}:{}@{}",
                self.camera_config.username,
                self.camera_config.password,
                self.camera_config
                    .rtsp_url
                    .trim_start_matches("rtsp://")
            )
        } else {
            self.camera_config.rtsp_url.clone()
        };

        // Parse split method
        let split_method = self.camera_config.recording.parse_split_method()?;

        // Build FFmpeg command
        let mut cmd = Command::new("ffmpeg");
        cmd.arg("-hide_banner")
            .arg("-loglevel")
            .arg("warning")
            .arg("-rtsp_transport")
            .arg("tcp") // TCP is more reliable than UDP
            // Some cameras emit irregular/missing PTS; generate stable PTS from wallclock to avoid per-second jitter in recordings.
            .arg("-fflags")
            .arg("+genpts")
            .arg("-use_wallclock_as_timestamps")
            .arg("1")
            .arg("-i")
            .arg(&rtsp_url);

        // Handle video and audio codecs separately
        if self.camera_config.recording.codec == "copy" {
            // Copy video but transcode audio to AAC for MP4 compatibility
            // Use 32k bitrate appropriate for 8000 Hz telephony-quality audio
            cmd.arg("-c:v").arg("copy")
               .arg("-c:a").arg("aac")
               .arg("-b:a").arg("32k") // 32k is appropriate for 8000 Hz mono audio
               .arg("-map").arg("0:v:0") // Map first video stream
               .arg("-map").arg("0:a:0?"); // Map first audio stream if exists
        } else {
            cmd.arg("-c").arg(&self.camera_config.recording.codec)
               .arg("-map").arg("0:v:0")
               .arg("-map").arg("0:a:0?");
        }

        cmd.arg("-f")
           .arg("segment"); // Use segment muxer for automatic splitting

        // Add split configuration based on method
        match split_method {
            SplitMethod::Time(duration) => {
                cmd.arg("-segment_time")
                    .arg(duration.as_secs().to_string());
                debug!(
                    camera = %self.camera_config.id,
                    split_time_secs = duration.as_secs(),
                    "Configured time-based splitting"
                );
            }
            SplitMethod::Size(size_bytes) => {
                // FFmpeg's segment muxer does not support size-based rotation; approximate by time.
                // Use an 8 Mbps heuristic (~1_000_000 bytes/s) to derive a segment_time.
                let approx_secs = (size_bytes / 1_000_000).max(10);
                cmd.arg("-segment_time").arg(approx_secs.to_string());
                warn!(
                    camera = %self.camera_config.id,
                    split_size_bytes = size_bytes,
                    approx_time_secs = approx_secs,
                    "FFmpeg segment muxer lacks size-based rotation; using time-based split to approximate target size"
                );
                debug!(
                    camera = %self.camera_config.id,
                    split_size_bytes = size_bytes,
                    approx_time_secs = approx_secs,
                    "Configured approximate size-based splitting via time"
                );
            }
        }

        // Additional segment options
        cmd.arg("-reset_timestamps")
            .arg("1") // Reset timestamps for each segment
            .arg("-strftime")
            .arg("1"); // Enable strftime in output pattern

        // Set output pattern with strftime support
        let strftime_pattern = format!(
            "{}_{}_%03d.mp4",
            self.output_pattern.display(),
            "%Y%m%d_%H%M%S"
        );
        cmd.arg(&strftime_pattern);

        // Configure stdio
        cmd.stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .stdin(Stdio::null());

        // Spawn the process
        let mut child = cmd.spawn().map_err(|e| {
            crate::SecCamError::RtspConnectionFailed {
                camera: self.camera_config.id.clone(),
                details: format!("Failed to spawn FFmpeg: {}", e),
            }
        })?;

        // Capture stderr for logging
        if let Some(stderr) = child.stderr.take() {
            let camera_id = self.camera_config.id.clone();
            tokio::spawn(async move {
                let reader = BufReader::new(stderr);
                let mut lines = reader.lines();

                while let Ok(Some(line)) = lines.next_line().await {
                    if !line.trim().is_empty() {
                        // Filter out common non-critical FFmpeg timestamp warnings
                        // These are automatically corrected by FFmpeg and clutter logs
                        if line.contains("Non-monoton") // Catches both "Non-monotonous" and "Non-monotonic"
                            || line.contains("Queue input is backward in time")
                            || line.contains("Timestamps are unset in a packet") {
                            continue;
                        }

                        // Log other FFmpeg messages
                        debug!(camera = %camera_id, ffmpeg_stderr = %line);
                    }
                }
            });
        }

        self.ffmpeg_process = Some(child);

        info!(
            camera = %self.camera_config.id,
            "FFmpeg process started successfully"
        );

        Ok(())
    }

    /// Stop FFmpeg recording process
    pub async fn stop(&mut self) -> crate::Result<()> {
        if let Some(mut child) = self.ffmpeg_process.take() {
            info!(camera = %self.camera_config.id, "Stopping FFmpeg process");

            // Send SIGTERM for graceful shutdown (finalizes MP4 files properly)
            #[cfg(unix)]
            {
                use nix::sys::signal::{kill, Signal};
                use nix::unistd::Pid;

                if let Some(pid) = child.id() {
                    let _ = kill(Pid::from_raw(pid as i32), Signal::SIGTERM);
                    debug!(camera = %self.camera_config.id, pid = pid, "Sent SIGTERM");
                }
            }

            // Wait for process to exit (with timeout)
            match tokio::time::timeout(
                std::time::Duration::from_secs(10),
                child.wait()
            ).await {
                Ok(Ok(status)) => {
                    info!(
                        camera = %self.camera_config.id,
                        exit_code = ?status.code(),
                        "FFmpeg process exited"
                    );
                }
                Ok(Err(e)) => {
                    error!(
                        camera = %self.camera_config.id,
                        error = %e,
                        "Error waiting for FFmpeg process"
                    );
                }
                Err(_) => {
                    warn!(
                        camera = %self.camera_config.id,
                        "FFmpeg process did not exit within timeout, killing"
                    );
                    let _ = child.kill().await;
                }
            }
        }

        Ok(())
    }

    /// Check if the stream is currently running
    pub fn is_running(&mut self) -> bool {
        if let Some(child) = &mut self.ffmpeg_process {
            match child.try_wait() {
                Ok(Some(_)) => {
                    // Process has exited
                    self.ffmpeg_process = None;
                    false
                }
                Ok(None) => true, // Still running
                Err(_) => {
                    self.ffmpeg_process = None;
                    false
                }
            }
        } else {
            false
        }
    }

    /// Get mutable reference to child process for monitoring
    pub fn get_child_mut(&mut self) -> Option<&mut Child> {
        self.ffmpeg_process.as_mut()
    }

    /// Check if exit status indicates a recoverable error
    pub fn is_recoverable_exit(status: &std::process::ExitStatus) -> bool {
        match status.code() {
            Some(0) => false, // Graceful exit (SIGTERM from us), don't retry
            Some(_) => true,  // Error exit code, retry
            None => {
                // Process terminated by signal
                #[cfg(unix)]
                {
                    use std::os::unix::process::ExitStatusExt;
                    // Don't retry if killed by SIGTERM (our graceful shutdown)
                    if let Some(signal) = status.signal() {
                        signal != 15 // SIGTERM = 15
                    } else {
                        true
                    }
                }
                #[cfg(not(unix))]
                {
                    true // On non-Unix, assume recoverable
                }
            }
        }
    }

    /// Get the camera ID
    pub fn camera_id(&self) -> &str {
        &self.camera_config.id
    }

    /// Get the camera name
    pub fn camera_name(&self) -> &str {
        &self.camera_config.name
    }

    /// Get the camera configuration
    pub fn camera_config(&self) -> &CameraConfig {
        &self.camera_config
    }
}

impl Drop for RtspStream {
    fn drop(&mut self) {
        if let Some(mut child) = self.ffmpeg_process.take() {
            // Best effort kill on drop
            let _ = child.start_kill();
        }
    }
}

// Note: On non-Unix systems, we don't have nix, so add this stub
#[cfg(not(unix))]
mod nix {
    pub mod sys {
        pub mod signal {
            pub struct Signal;
            pub fn kill(_: i32, _: Signal) -> Result<(), ()> {
                Ok(())
            }
        }
    }
    pub mod unistd {
        pub struct Pid(i32);
        impl Pid {
            pub fn from_raw(pid: i32) -> Self {
                Self(pid)
            }
        }
    }
}
