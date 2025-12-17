pub mod loader;
pub mod schema;

pub use loader::ConfigLoader;
pub use schema::{AppConfig, CameraConfig, GlobalConfig, RecordingConfig, RetentionConfig, StorageConfig, PreviewConfig, ReconnectConfig, SplitMethod};
