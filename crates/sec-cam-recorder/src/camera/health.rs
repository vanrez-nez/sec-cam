use std::sync::atomic::{AtomicUsize, Ordering};

pub struct HealthMonitor {
    restart_count: AtomicUsize,
    max_restarts: usize,
}

impl HealthMonitor {
    pub fn new(max_restarts: usize) -> Self {
        Self {
            restart_count: AtomicUsize::new(0),
            max_restarts,
        }
    }

    /// Check if can retry (before attempting restart)
    pub fn can_retry(&self) -> bool {
        self.restart_count.load(Ordering::Relaxed) < self.max_restarts
    }

    /// Record a restart attempt
    /// Returns Ok if under limit, Err if exceeded
    pub fn record_restart(&self, camera_id: &str) -> crate::Result<()> {
        let count = self.restart_count.fetch_add(1, Ordering::Relaxed) + 1;
        if count > self.max_restarts {
            Err(crate::SecCamError::MaxRestartsExceeded(
                camera_id.to_string(),
            ))
        } else {
            Ok(())
        }
    }

    /// Record successful stable connection (reset counter)
    pub fn record_success(&self) {
        self.restart_count.store(0, Ordering::Relaxed);
    }

    /// Get current restart count
    pub fn get_restart_count(&self) -> usize {
        self.restart_count.load(Ordering::Relaxed)
    }

    /// Reset all state
    pub fn reset(&self) {
        self.restart_count.store(0, Ordering::Relaxed);
    }
}
