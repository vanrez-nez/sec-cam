pub mod config;
pub mod constants;
pub mod error;
pub mod models;
pub mod storage;

// Re-exports for convenience
pub use config::{
    AppConfig, CameraConfig, ConfigLoader, PreviewConfig, RecordingConfig, ReconnectConfig,
    RetentionConfig, SplitMethod, StorageConfig,
};
pub use constants::RecordingStatus;
pub use error::{Result, SecCamError};
pub use models::RecordingMetadata;
pub use storage::PathGenerator;
