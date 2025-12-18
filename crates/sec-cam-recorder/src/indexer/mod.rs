/// Auto-indexer for immediate recording metadata insertion
///
/// Watches the recordings directory for new MP4 files and immediately
/// indexes them into the shared database, making them available to the API
/// without manual indexing.

#[cfg(feature = "auto-index")]
pub mod watcher;

#[cfg(feature = "auto-index")]
pub use watcher::RecordingIndexer;

#[cfg(not(feature = "auto-index"))]
pub struct RecordingIndexer;

#[cfg(not(feature = "auto-index"))]
impl RecordingIndexer {
    pub fn new(_pool: sqlx::SqlitePool, _base_path: std::path::PathBuf) -> Self {
        Self
    }

    pub async fn start(&self) -> anyhow::Result<()> {
        tracing::warn!("Auto-indexing feature is disabled. Enable with --features auto-index");
        Ok(())
    }
}
