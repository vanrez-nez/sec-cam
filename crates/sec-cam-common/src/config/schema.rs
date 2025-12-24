use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AppConfig {
    pub global: GlobalConfig,
    #[serde(default)]
    pub server: ServerConfig,
    pub storage: StorageConfig,
    #[serde(default)]
    pub mediamtx: MediaMtxConfig,
    pub cameras: Vec<CameraConfig>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GlobalConfig {
    #[serde(default = "default_log_level")]
    pub log_level: String,

    #[serde(default = "default_log_directory")]
    pub log_directory: String,

    #[serde(default = "default_max_log_files")]
    pub max_log_files: usize,

    #[serde(default = "default_health_check_interval")]
    pub health_check_interval_secs: u64,

    #[serde(default = "default_max_restart_attempts")]
    pub max_restart_attempts: usize,

    #[serde(default = "default_restart_backoff")]
    pub restart_backoff_secs: Vec<u64>,

    #[serde(default = "default_camera_probe_interval")]
    pub camera_probe_interval_secs: u64,

    #[serde(default = "default_camera_probe_timeout")]
    pub camera_probe_timeout_secs: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ServerConfig {
    #[serde(default = "default_server_host")]
    pub host: String,

    #[serde(default = "default_server_port")]
    pub port: u16,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: default_server_host(),
            port: default_server_port(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MediaMtxConfig {
    #[serde(default = "default_mediamtx_enabled")]
    pub enabled: bool,

    #[serde(default = "default_mediamtx_host")]
    pub host: String,

    #[serde(default = "default_mediamtx_rtsp_port")]
    pub rtsp_port: u16,

    #[serde(default = "default_mediamtx_webrtc_port")]
    pub webrtc_port: u16,

    #[serde(default = "default_mediamtx_api_port")]
    pub api_port: u16,
}

impl Default for MediaMtxConfig {
    fn default() -> Self {
        Self {
            enabled: default_mediamtx_enabled(),
            host: default_mediamtx_host(),
            rtsp_port: default_mediamtx_rtsp_port(),
            webrtc_port: default_mediamtx_webrtc_port(),
            api_port: default_mediamtx_api_port(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct StorageConfig {
    pub base_directory: String,

    #[serde(default = "default_directory_structure")]
    pub directory_structure: String,

    #[serde(default = "default_filename_pattern")]
    pub filename_pattern: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CameraConfig {
    pub id: String,
    pub name: String,

    #[serde(default = "default_true")]
    pub enabled: bool,

    pub rtsp_url: String,
    pub username: String,
    pub password: String,
    pub recording: RecordingConfig,
    pub preview: PreviewConfig,
    pub retention: RetentionConfig,
    pub reconnect: ReconnectConfig,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RecordingConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,

    pub split_method: String, // "time" or "size"
    pub split_value: String, // e.g., "1h" or "1GB"

    #[serde(default = "default_codec")]
    pub codec: String, // "copy" or specific codec

    #[serde(default = "default_container")]
    pub container: String, // "mp4", "mkv", etc.
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PreviewConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,

    #[serde(default = "default_preview_mode")]
    pub mode: String, // "static" or "live"

    pub interval: String, // e.g., "5m"

    #[serde(default = "default_preview_resolution")]
    pub resolution: String, // e.g., "640x480"

    #[serde(default = "default_quality")]
    pub quality: u8, // 0-100
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RetentionConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,

    // Time-based retention (optional)
    #[serde(default)]
    pub keep_hours: Option<u64>,

    // Storage-based retention (optional)
    #[serde(default)]
    pub max_storage_mb: Option<u64>, // Max storage per camera in MB

    #[serde(default)]
    pub min_free_space_mb: Option<u64>, // Keep at least this much free on disk in MB

    #[serde(default)]
    pub max_disk_usage_percent: Option<u8>, // Stop recording when disk is X% full

    #[serde(default = "default_check_interval")]
    pub check_interval: String, // e.g., "1h"
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ReconnectConfig {
    #[serde(default = "default_max_attempts")]
    pub max_attempts: usize,

    #[serde(default = "default_initial_delay")]
    pub initial_delay_secs: u64,

    #[serde(default = "default_max_delay")]
    pub max_delay_secs: u64,

    #[serde(default = "default_backoff_multiplier")]
    pub backoff_multiplier: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SplitMethod {
    Time(Duration),
    Size(u64), // bytes
}

// Default functions
fn default_log_level() -> String {
    "info".to_string()
}

fn default_log_directory() -> String {
    "./logs".to_string()
}

fn default_max_log_files() -> usize {
    7
}

fn default_health_check_interval() -> u64 {
    30
}

fn default_max_restart_attempts() -> usize {
    5
}

fn default_restart_backoff() -> Vec<u64> {
    vec![5, 10, 30, 60, 300]
}

fn default_camera_probe_interval() -> u64 {
    30
}

fn default_camera_probe_timeout() -> u64 {
    5
}

fn default_directory_structure() -> String {
    "{camera_name}/{date}".to_string()
}

fn default_filename_pattern() -> String {
    "{camera_name}_{timestamp}.mp4".to_string()
}

fn default_true() -> bool {
    true
}

fn default_codec() -> String {
    "copy".to_string()
}

fn default_container() -> String {
    "mp4".to_string()
}

fn default_preview_resolution() -> String {
    "640x480".to_string()
}

fn default_quality() -> u8 {
    85
}

fn default_preview_mode() -> String {
    "static".to_string()
}

fn default_check_interval() -> String {
    "1h".to_string()
}

fn default_max_attempts() -> usize {
    10
}

fn default_initial_delay() -> u64 {
    5
}

fn default_max_delay() -> u64 {
    300
}

fn default_backoff_multiplier() -> f64 {
    2.0
}

fn default_server_host() -> String {
    "0.0.0.0".to_string()
}

fn default_server_port() -> u16 {
    8080
}

fn default_mediamtx_enabled() -> bool {
    false
}

fn default_mediamtx_host() -> String {
    "localhost".to_string()
}

fn default_mediamtx_rtsp_port() -> u16 {
    8554
}

fn default_mediamtx_webrtc_port() -> u16 {
    8889
}

fn default_mediamtx_api_port() -> u16 {
    9997
}

impl RecordingConfig {
    /// Parse split_value into SplitMethod enum
    pub fn parse_split_method(&self) -> crate::Result<SplitMethod> {
        match self.split_method.as_str() {
            "time" => {
                let duration = humantime::parse_duration(&self.split_value)
                    .map_err(|e| crate::SecCamError::InvalidSplitValue(format!("time: {}", e)))?;
                Ok(SplitMethod::Time(duration))
            }
            "size" => {
                // Parse human-readable size (e.g., "1GB", "500MB")
                let size_str = self.split_value.to_uppercase();
                let size = if let Some(stripped) = size_str.strip_suffix("GB") {
                    stripped.parse::<u64>()
                        .map_err(|e| crate::SecCamError::InvalidSplitValue(format!("size: {}", e)))?
                        * 1_000_000_000
                } else if let Some(stripped) = size_str.strip_suffix("MB") {
                    stripped.parse::<u64>()
                        .map_err(|e| crate::SecCamError::InvalidSplitValue(format!("size: {}", e)))?
                        * 1_000_000
                } else if let Some(stripped) = size_str.strip_suffix("KB") {
                    stripped.parse::<u64>()
                        .map_err(|e| crate::SecCamError::InvalidSplitValue(format!("size: {}", e)))?
                        * 1_000
                } else {
                    // Assume bytes
                    size_str.parse::<u64>()
                        .map_err(|e| crate::SecCamError::InvalidSplitValue(format!("size: {}", e)))?
                };
                Ok(SplitMethod::Size(size))
            }
            _ => Err(crate::SecCamError::InvalidSplitValue(format!(
                "unknown method: {}",
                self.split_method
            ))),
        }
    }
}

impl PreviewConfig {
    /// Parse interval string into Duration
    pub fn parse_interval(&self) -> crate::Result<Duration> {
        humantime::parse_duration(&self.interval).map_err(|e| {
            crate::SecCamError::InvalidConfig {
                field: "preview.interval".to_string(),
                reason: e.to_string(),
            }
        })
    }

    /// Parse resolution string (e.g., "640x480") into (width, height)
    pub fn parse_resolution(&self) -> crate::Result<(u32, u32)> {
        let parts: Vec<&str> = self.resolution.split('x').collect();
        if parts.len() != 2 {
            return Err(crate::SecCamError::InvalidConfig {
                field: "preview.resolution".to_string(),
                reason: "must be in format WIDTHxHEIGHT".to_string(),
            });
        }

        let width: u32 = parts[0].parse().map_err(|_| {
            crate::SecCamError::InvalidConfig {
                field: "preview.resolution".to_string(),
                reason: "width must be a number".to_string(),
            }
        })?;

        let height: u32 = parts[1].parse().map_err(|_| {
            crate::SecCamError::InvalidConfig {
                field: "preview.resolution".to_string(),
                reason: "height must be a number".to_string(),
            }
        })?;

        Ok((width, height))
    }

    /// Validate preview mode
    pub fn validate_mode(&self) -> crate::Result<()> {
        match self.mode.as_str() {
            "static" | "live" => Ok(()),
            _ => Err(crate::SecCamError::InvalidConfig {
                field: "preview.mode".to_string(),
                reason: format!("must be 'static' or 'live', got '{}'", self.mode),
            }),
        }
    }
}

impl RetentionConfig {
    /// Parse check_interval string into Duration
    pub fn parse_check_interval(&self) -> crate::Result<Duration> {
        humantime::parse_duration(&self.check_interval).map_err(|e| {
            crate::SecCamError::InvalidConfig {
                field: "retention.check_interval".to_string(),
                reason: e.to_string(),
            }
        })
    }

    /// Validate retention configuration
    pub fn validate(&self) -> crate::Result<()> {
        if self.enabled {
            // Ensure at least one retention method is specified
            if self.keep_hours.is_none()
                && self.max_storage_mb.is_none()
                && self.min_free_space_mb.is_none()
                && self.max_disk_usage_percent.is_none()
            {
                return Err(crate::SecCamError::InvalidConfig {
                    field: "retention".to_string(),
                    reason: "at least one retention method must be specified when enabled (keep_hours, max_storage_mb, min_free_space_mb, or max_disk_usage_percent)".to_string(),
                });
            }

            // Validate max_disk_usage_percent is within valid range (1-100)
            if let Some(percent) = self.max_disk_usage_percent {
                if percent == 0 || percent > 100 {
                    return Err(crate::SecCamError::InvalidConfig {
                        field: "retention.max_disk_usage_percent".to_string(),
                        reason: "must be between 1 and 100".to_string(),
                    });
                }
            }
        }

        // Validate check_interval format
        self.parse_check_interval()?;

        Ok(())
    }
}

impl CameraConfig {
    /// Validate camera configuration
    pub fn validate(&self) -> crate::Result<()> {
        if self.id.is_empty() {
            return Err(crate::SecCamError::InvalidConfig {
                field: "camera.id".to_string(),
                reason: "cannot be empty".to_string(),
            });
        }

        if self.name.is_empty() {
            return Err(crate::SecCamError::InvalidConfig {
                field: "camera.name".to_string(),
                reason: "cannot be empty".to_string(),
            });
        }

        if self.rtsp_url.is_empty() {
            return Err(crate::SecCamError::InvalidConfig {
                field: "camera.rtsp_url".to_string(),
                reason: "cannot be empty".to_string(),
            });
        }

        // Validate split method
        self.recording.parse_split_method()?;

        // Validate preview config
        self.preview.parse_interval()?;
        self.preview.parse_resolution()?;
        self.preview.validate_mode()?;

        // Validate retention config
        self.retention.validate()?;

        Ok(())
    }
}

impl AppConfig {
    /// Validate entire configuration
    pub fn validate(&self) -> crate::Result<()> {
        // Validate each camera
        for camera in &self.cameras {
            camera.validate()?;
        }

        // Check for duplicate camera IDs
        let mut seen_ids = std::collections::HashSet::new();
        for camera in &self.cameras {
            if !seen_ids.insert(&camera.id) {
                return Err(crate::SecCamError::InvalidConfig {
                    field: "cameras".to_string(),
                    reason: format!("duplicate camera ID: {}", camera.id),
                });
            }
        }

        Ok(())
    }
}
