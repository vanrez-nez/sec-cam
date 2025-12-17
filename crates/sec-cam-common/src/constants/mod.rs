use serde::{Deserialize, Serialize};

/// Recording status in the system
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RecordingStatus {
    /// Recording is active and accessible
    Active,
    /// Recording has been deleted
    Deleted,
    /// Recording file is corrupted or unreadable
    Corrupted,
}

impl RecordingStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            RecordingStatus::Active => "active",
            RecordingStatus::Deleted => "deleted",
            RecordingStatus::Corrupted => "corrupted",
        }
    }
}

impl std::fmt::Display for RecordingStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
