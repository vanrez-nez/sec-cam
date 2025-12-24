use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Recording metadata stored in database
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Recording {
    pub id: i64,
    pub camera_id: String,
    pub camera_name: String,
    pub filename: String,
    pub file_path: String,

    // Time information
    #[serde(with = "chrono::serde::ts_seconds")]
    pub start_time: DateTime<Utc>,
    #[serde(with = "chrono::serde::ts_seconds_option")]
    pub end_time: Option<DateTime<Utc>>,
    #[serde(with = "chrono::serde::ts_seconds")]
    pub created_at: DateTime<Utc>,

    // Video metadata
    pub duration_secs: Option<i64>,
    pub file_size_bytes: i64,
    pub codec: Option<String>,
    pub resolution: Option<String>,
    pub fps: Option<i64>,

    // Status
    pub status: String,
    #[serde(with = "chrono::serde::ts_seconds")]
    pub indexed_at: DateTime<Utc>,
}

/// Camera status information (database model)
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct CameraStatus {
    pub camera_id: String,
    pub camera_name: String,
    pub enabled: bool,
    pub recording_state: String,
    pub connection_status: Option<String>,
    #[serde(with = "chrono::serde::ts_seconds_option")]
    pub last_heartbeat: Option<DateTime<Utc>>,
    #[serde(with = "chrono::serde::ts_seconds_option")]
    pub last_ping: Option<DateTime<Utc>>,
    pub error_message: Option<String>,
    #[serde(with = "chrono::serde::ts_seconds")]
    pub updated_at: DateTime<Utc>,
}

/// Camera status for API responses with dual status tracking
#[derive(Debug, Clone, Serialize)]
pub struct CameraStatusResponse {
    pub connection_status: String,  // "online" | "offline" | "unknown"
    pub recording_status: String,   // "recording" | "idle" | "error"
    #[serde(with = "chrono::serde::ts_seconds_option")]
    pub last_heartbeat: Option<DateTime<Utc>>,
    #[serde(with = "chrono::serde::ts_seconds_option")]
    pub last_ping: Option<DateTime<Utc>>,
    #[serde(with = "chrono::serde::ts_seconds")]
    pub updated_at: DateTime<Utc>,
}

impl From<CameraStatus> for CameraStatusResponse {
    fn from(status: CameraStatus) -> Self {
        let now = Utc::now();

        // Connection status from ping (with staleness check)
        let connection_status = match status.connection_status.as_deref() {
            Some("online") | Some("offline") => {
                // Check if ping is recent (within 60 seconds - 2x default interval)
                if let Some(last_ping) = status.last_ping {
                    let age = now.signed_duration_since(last_ping);
                    if age.num_seconds() > 60 {
                        "unknown".to_string()
                    } else {
                        status.connection_status.unwrap_or_else(|| "unknown".to_string())
                    }
                } else {
                    "unknown".to_string()
                }
            }
            _ => "unknown".to_string(),
        };

        // Recording status from heartbeat
        let recording_status = match status.last_heartbeat {
            Some(heartbeat) => {
                let age = now.signed_duration_since(heartbeat);

                if age.num_seconds() > 20 {
                    "idle".to_string()
                } else {
                    // Map database recording_state to response status
                    match status.recording_state.as_str() {
                        "online" => "recording".to_string(),
                        "offline" => "idle".to_string(),
                        "error" => "error".to_string(),
                        _ => status.recording_state.clone(),
                    }
                }
            }
            None => "idle".to_string(),
        };

        Self {
            connection_status,
            recording_status,
            last_heartbeat: status.last_heartbeat,
            last_ping: status.last_ping,
            updated_at: status.updated_at,
        }
    }
}

/// Live stream session tracking
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct StreamSession {
    pub session_id: String,
    pub camera_id: String,
    #[serde(with = "chrono::serde::ts_seconds")]
    pub started_at: DateTime<Utc>,
    #[serde(with = "chrono::serde::ts_seconds")]
    pub last_access: DateTime<Utc>,
    pub format: String,
    pub pid: Option<i64>,
}

/// Query parameters for listing recordings
#[derive(Debug, Clone, Deserialize)]
pub struct RecordingFilter {
    pub camera_id: Option<String>,
    pub start_date: Option<DateTime<Utc>>,
    pub end_date: Option<DateTime<Utc>>,
    pub min_duration: Option<i64>,
    pub max_duration: Option<i64>,
    pub min_size: Option<i64>,
    pub max_size: Option<i64>,
    pub status: Option<String>,
    pub page: Option<u32>,
    pub per_page: Option<u32>,
    pub sort_by: Option<String>,
    pub order: Option<String>,
}

impl Default for RecordingFilter {
    fn default() -> Self {
        Self {
            camera_id: None,
            start_date: None,
            end_date: None,
            min_duration: None,
            max_duration: None,
            min_size: None,
            max_size: None,
            status: Some("active".to_string()),
            page: Some(1),
            per_page: Some(50),
            sort_by: Some("start_time".to_string()),
            order: Some("desc".to_string()),
        }
    }
}

/// Paginated response
#[derive(Debug, Serialize)]
pub struct PaginatedRecordings {
    pub recordings: Vec<Recording>,
    pub total: i64,
    pub page: u32,
    pub per_page: u32,
    pub total_pages: u32,
}

/// New recording to insert
#[derive(Debug, Clone)]
pub struct NewRecording {
    pub camera_id: String,
    pub camera_name: String,
    pub filename: String,
    pub file_path: String,
    pub start_time: DateTime<Utc>,
    pub end_time: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub duration_secs: Option<i64>,
    pub file_size_bytes: i64,
    pub codec: Option<String>,
    pub resolution: Option<String>,
    pub fps: Option<i64>,
    pub status: String,
    pub indexed_at: DateTime<Utc>,
}

// ===== Export Job Models =====

/// Export job status enum
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ExportStatus {
    Pending,
    Queued,
    Processing,
    Completed,
    Failed,
    Cancelled,
}

impl ExportStatus {
    pub fn as_str(&self) -> &str {
        match self {
            ExportStatus::Pending => "pending",
            ExportStatus::Queued => "queued",
            ExportStatus::Processing => "processing",
            ExportStatus::Completed => "completed",
            ExportStatus::Failed => "failed",
            ExportStatus::Cancelled => "cancelled",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "pending" => Some(ExportStatus::Pending),
            "queued" => Some(ExportStatus::Queued),
            "processing" => Some(ExportStatus::Processing),
            "completed" => Some(ExportStatus::Completed),
            "failed" => Some(ExportStatus::Failed),
            "cancelled" => Some(ExportStatus::Cancelled),
            _ => None,
        }
    }
}

/// Export job record from database
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ExportJob {
    pub id: i64,
    pub job_id: String,
    pub camera_id: String,

    #[serde(with = "chrono::serde::ts_seconds")]
    pub start_time: DateTime<Utc>,
    #[serde(with = "chrono::serde::ts_seconds")]
    pub end_time: DateTime<Utc>,

    pub output_format: String,
    pub resolution: Option<String>,
    pub speed_factor: f64,

    pub status: String, // Stored as TEXT in DB
    pub progress_percent: i64,
    pub error_message: Option<String>,

    pub output_path: Option<String>,
    pub output_size_bytes: Option<i64>,
    pub ffmpeg_pid: Option<i64>,

    #[serde(with = "chrono::serde::ts_seconds")]
    pub created_at: DateTime<Utc>,
    #[serde(with = "chrono::serde::ts_seconds_option")]
    pub started_at: Option<DateTime<Utc>>,
    #[serde(with = "chrono::serde::ts_seconds_option")]
    pub completed_at: Option<DateTime<Utc>>,
    #[serde(with = "chrono::serde::ts_seconds")]
    pub expires_at: DateTime<Utc>,

    pub source_recording_ids: Option<String>,
}

/// Time range specification for export requests
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum TimeRangeSpec {
    Duration {
        start_time: DateTime<Utc>,
        duration_secs: i64,
    },
    Range {
        start_time: DateTime<Utc>,
        end_time: DateTime<Utc>,
    },
}

impl TimeRangeSpec {
    pub fn to_range(&self) -> (DateTime<Utc>, DateTime<Utc>) {
        match self {
            TimeRangeSpec::Duration {
                start_time,
                duration_secs,
            } => {
                let end_time = *start_time + chrono::Duration::seconds(*duration_secs);
                (*start_time, end_time)
            }
            TimeRangeSpec::Range {
                start_time,
                end_time,
            } => (*start_time, *end_time),
        }
    }
}

/// Request to create new export
#[derive(Debug, Deserialize)]
pub struct CreateExportRequest {
    pub camera_id: String,

    // Time range specification (support both types)
    #[serde(flatten)]
    pub time_range: TimeRangeSpec,

    // Processing options
    #[serde(default = "default_output_format")]
    pub output_format: String, // mp4, mkv, webm

    pub resolution: Option<String>, // "1280x720", "1920x1080", null = original

    #[serde(default = "default_speed_factor")]
    pub speed_factor: f64, // 0.25 to 4.0 (slow-mo to timelapse)
}

fn default_output_format() -> String {
    "mp4".to_string()
}

fn default_speed_factor() -> f64 {
    1.0
}

/// Response with job details
#[derive(Debug, Serialize)]
pub struct ExportJobResponse {
    pub job_id: String,
    pub camera_id: String,
    #[serde(with = "chrono::serde::ts_seconds")]
    pub start_time: DateTime<Utc>,
    #[serde(with = "chrono::serde::ts_seconds")]
    pub end_time: DateTime<Utc>,
    pub output_format: String,
    pub resolution: Option<String>,
    pub speed_factor: f64,

    pub status: ExportStatus,
    pub progress_percent: i64,
    pub error_message: Option<String>,

    #[serde(with = "chrono::serde::ts_seconds")]
    pub created_at: DateTime<Utc>,
    #[serde(with = "chrono::serde::ts_seconds_option")]
    pub started_at: Option<DateTime<Utc>>,
    #[serde(with = "chrono::serde::ts_seconds_option")]
    pub completed_at: Option<DateTime<Utc>>,
    #[serde(with = "chrono::serde::ts_seconds")]
    pub expires_at: DateTime<Utc>,

    // Include download URL if completed
    pub download_url: Option<String>,
    pub file_size_bytes: Option<i64>,
}

impl From<ExportJob> for ExportJobResponse {
    fn from(job: ExportJob) -> Self {
        let status = ExportStatus::from_str(&job.status).unwrap_or(ExportStatus::Pending);

        let download_url = if status == ExportStatus::Completed {
            Some(format!("/api/v1/exports/{}/download", job.job_id))
        } else {
            None
        };

        ExportJobResponse {
            job_id: job.job_id,
            camera_id: job.camera_id,
            start_time: job.start_time,
            end_time: job.end_time,
            output_format: job.output_format,
            resolution: job.resolution,
            speed_factor: job.speed_factor,
            status,
            progress_percent: job.progress_percent,
            error_message: job.error_message,
            created_at: job.created_at,
            started_at: job.started_at,
            completed_at: job.completed_at,
            expires_at: job.expires_at,
            download_url,
            file_size_bytes: job.output_size_bytes,
        }
    }
}

/// Filter for listing exports
#[derive(Debug, Deserialize)]
pub struct ExportFilter {
    pub camera_id: Option<String>,
    pub status: Option<String>,
    pub page: Option<u32>,
    pub per_page: Option<u32>,
}

impl Default for ExportFilter {
    fn default() -> Self {
        Self {
            camera_id: None,
            status: None,
            page: Some(1),
            per_page: Some(50),
        }
    }
}

/// Paginated exports response
#[derive(Debug, Serialize)]
pub struct PaginatedExports {
    pub exports: Vec<ExportJobResponse>,
    pub total: i64,
    pub page: u32,
    pub per_page: u32,
    pub total_pages: u32,
}

// ===== Camera Management Models =====

/// Camera with status information
#[derive(Debug, Clone, Serialize)]
pub struct CameraWithStatus {
    #[serde(flatten)]
    pub config: sec_cam_common::config::schema::CameraConfig,
    pub status: Option<CameraStatusResponse>,
    pub preview_url: Option<String>,
}

/// Request to create a new camera
#[derive(Debug, Deserialize)]
pub struct CreateCameraRequest {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub enabled: bool,
    pub rtsp_url: String,
    pub username: String,
    pub password: String,
    pub recording: sec_cam_common::config::schema::RecordingConfig,
    pub preview: sec_cam_common::config::schema::PreviewConfig,
    pub retention: sec_cam_common::config::schema::RetentionConfig,
    pub reconnect: sec_cam_common::config::schema::ReconnectConfig,
}

/// Request to update a camera
#[derive(Debug, Deserialize)]
pub struct UpdateCameraRequest {
    pub name: Option<String>,
    pub enabled: Option<bool>,
    pub rtsp_url: Option<String>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub recording: Option<sec_cam_common::config::schema::RecordingConfig>,
    pub preview: Option<sec_cam_common::config::schema::PreviewConfig>,
    pub retention: Option<sec_cam_common::config::schema::RetentionConfig>,
    pub reconnect: Option<sec_cam_common::config::schema::ReconnectConfig>,
}

// ===== Config Management Models =====

/// Full system configuration response
pub type SystemConfig = sec_cam_common::config::schema::AppConfig;

/// Request to update global config
#[derive(Debug, Deserialize)]
pub struct UpdateGlobalConfigRequest {
    pub log_level: Option<String>,
    pub log_directory: Option<String>,
    pub max_log_files: Option<usize>,
    pub health_check_interval_secs: Option<u64>,
    pub max_restart_attempts: Option<usize>,
    pub restart_backoff_secs: Option<Vec<u64>>,
    pub camera_probe_interval_secs: Option<u64>,
    pub camera_probe_timeout_secs: Option<u64>,
}

/// Request to update storage config
#[derive(Debug, Deserialize)]
pub struct UpdateStorageConfigRequest {
    pub base_directory: Option<String>,
    pub directory_structure: Option<String>,
    pub filename_pattern: Option<String>,
}

// ===== User Authentication Models =====

/// User record from database
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct User {
    pub id: i64,
    pub username: String,
    #[serde(skip_serializing)]  // Never serialize password hash
    pub password_hash: String,
    pub role: String,
    pub token_expiration_hours: i64,

    #[serde(with = "chrono::serde::ts_seconds")]
    pub created_at: DateTime<Utc>,
    #[serde(with = "chrono::serde::ts_seconds")]
    pub updated_at: DateTime<Utc>,
    #[serde(with = "chrono::serde::ts_seconds_option")]
    pub last_login: Option<DateTime<Utc>>,

    pub active: bool,
}

/// New user to insert
#[derive(Debug, Clone)]
pub struct NewUser {
    pub username: String,
    pub password_hash: String,
    pub role: String,
    pub token_expiration_hours: i64,
}
