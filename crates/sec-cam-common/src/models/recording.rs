use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::constants::RecordingStatus;

/// Metadata about a recording file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordingMetadata {
    /// Unique camera identifier
    pub camera_id: String,
    /// Human-readable camera name
    pub camera_name: String,
    /// Filename (e.g., Camera_Name_20251216_123456_001.mp4)
    pub filename: String,
    /// Full path to the recording file
    pub file_path: String,

    /// When the recording started
    pub start_time: DateTime<Utc>,
    /// When the recording ended (if known)
    pub end_time: Option<DateTime<Utc>>,
    /// File creation timestamp
    pub created_at: DateTime<Utc>,

    /// Duration in seconds (from FFprobe or calculated)
    pub duration_secs: Option<i64>,
    /// File size in bytes
    pub file_size_bytes: i64,
    /// Video codec (h264, h265, etc.)
    pub codec: Option<String>,
    /// Resolution (1920x1080, etc.)
    pub resolution: Option<String>,
    /// Frames per second
    pub fps: Option<i64>,

    /// Recording status
    pub status: RecordingStatus,
}
