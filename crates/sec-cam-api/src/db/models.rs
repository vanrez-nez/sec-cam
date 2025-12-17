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

/// Camera status information
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct CameraStatus {
    pub camera_id: String,
    pub camera_name: String,
    pub enabled: bool,
    pub recording_state: String,
    #[serde(with = "chrono::serde::ts_seconds_option")]
    pub last_heartbeat: Option<DateTime<Utc>>,
    pub error_message: Option<String>,
    #[serde(with = "chrono::serde::ts_seconds")]
    pub updated_at: DateTime<Utc>,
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
