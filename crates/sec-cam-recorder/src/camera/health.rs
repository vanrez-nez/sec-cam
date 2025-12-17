// Health monitor - to be implemented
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

    pub fn record_restart(&self) -> crate::Result<()> {
        let count = self.restart_count.fetch_add(1, Ordering::Relaxed) + 1;
        if count > self.max_restarts {
            Err(crate::SecCamError::MaxRestartsExceeded("camera".to_string()))
        } else {
            Ok(())
        }
    }

    pub fn reset(&self) {
        self.restart_count.store(0, Ordering::Relaxed);
    }
}
