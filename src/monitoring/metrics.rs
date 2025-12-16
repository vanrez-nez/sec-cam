use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use parking_lot::Mutex;
use std::time::Instant;

#[derive(Debug, Clone)]
pub struct CameraMetrics {
    pub frames_recorded: Arc<AtomicU64>,
    pub bytes_written: Arc<AtomicU64>,
    pub reconnections: Arc<AtomicU64>,
    pub last_error: Arc<Mutex<Option<String>>>,
    pub uptime: Instant,
}

impl CameraMetrics {
    pub fn new() -> Self {
        Self {
            frames_recorded: Arc::new(AtomicU64::new(0)),
            bytes_written: Arc::new(AtomicU64::new(0)),
            reconnections: Arc::new(AtomicU64::new(0)),
            last_error: Arc::new(Mutex::new(None)),
            uptime: Instant::now(),
        }
    }

    pub fn record_frame(&self) {
        self.frames_recorded.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_bytes(&self, bytes: u64) {
        self.bytes_written.fetch_add(bytes, Ordering::Relaxed);
    }

    pub fn record_reconnection(&self) {
        self.reconnections.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_error(&self, error: String) {
        *self.last_error.lock() = Some(error);
    }

    pub fn get_snapshot(&self) -> MetricsSnapshot {
        MetricsSnapshot {
            frames_recorded: self.frames_recorded.load(Ordering::Relaxed),
            bytes_written: self.bytes_written.load(Ordering::Relaxed),
            reconnections: self.reconnections.load(Ordering::Relaxed),
            last_error: self.last_error.lock().clone(),
            uptime_secs: self.uptime.elapsed().as_secs(),
        }
    }
}

impl Default for CameraMetrics {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct MetricsSnapshot {
    pub frames_recorded: u64,
    pub bytes_written: u64,
    pub reconnections: u64,
    pub last_error: Option<String>,
    pub uptime_secs: u64,
}

pub struct MetricsCollector {
    cameras: Arc<Mutex<HashMap<String, CameraMetrics>>>,
}

impl MetricsCollector {
    pub fn new() -> Self {
        Self {
            cameras: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn register_camera(&self, camera_id: String) -> CameraMetrics {
        let metrics = CameraMetrics::new();
        self.cameras.lock().insert(camera_id, metrics.clone());
        metrics
    }

    pub fn get_camera_metrics(&self, camera_id: &str) -> Option<CameraMetrics> {
        self.cameras.lock().get(camera_id).cloned()
    }

    pub fn get_all_snapshots(&self) -> HashMap<String, MetricsSnapshot> {
        self.cameras
            .lock()
            .iter()
            .map(|(id, metrics)| (id.clone(), metrics.get_snapshot()))
            .collect()
    }

    pub fn remove_camera(&self, camera_id: &str) {
        self.cameras.lock().remove(camera_id);
    }
}

impl Default for MetricsCollector {
    fn default() -> Self {
        Self::new()
    }
}
