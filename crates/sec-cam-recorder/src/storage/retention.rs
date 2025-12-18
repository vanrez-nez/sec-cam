// Retention manager - to be implemented
use std::path::PathBuf;
use std::time::Duration;

// Placeholder until retention cleanup is implemented; keep fields for future logic.
#[allow(dead_code)]
pub struct RetentionManager {
    base_path: PathBuf,
    retention_hours: u64,
    check_interval: Duration,
}

impl RetentionManager {
    pub fn new(base_path: PathBuf, retention_hours: u64, check_interval: Duration) -> Self {
        Self {
            base_path,
            retention_hours,
            check_interval,
        }
    }
}
