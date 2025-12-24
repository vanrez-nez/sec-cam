// Re-export common for backward compatibility
pub use sec_cam_common::{config, error, storage::PathGenerator};
pub use sec_cam_common::{Result, SecCamError};

// Recorder-specific modules
pub mod camera;
pub mod monitoring;
pub mod preview;
pub mod service;

// Auto-indexer for immediate database updates
pub mod indexer;

// Camera status tracking (requires database)
#[cfg(feature = "auto-index")]
pub mod status;

// Storage module: re-export common's PathGenerator, plus recorder-specific modules
pub mod storage {
    pub use sec_cam_common::storage::*;
    pub mod retention;
    pub mod splitter;
    pub mod writer;
}
