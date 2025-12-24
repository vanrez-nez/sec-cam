use std::io;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SecCamError {
    #[error("RTSP connection failed for camera '{camera}': {details}")]
    RtspConnectionFailed { camera: String, details: String },

    #[error("Stream timeout for camera '{0}'")]
    StreamTimeout(String),

    #[error("Stream read error for camera '{camera}': {details}")]
    StreamReadError { camera: String, details: String },

    #[error("File write error: {0}")]
    FileWriteError(#[from] io::Error),

    #[error("Configuration error: {0}")]
    ConfigError(String),

    #[error("Configuration file not found: {0}")]
    ConfigFileNotFound(String),

    #[error("Invalid configuration: {field} - {reason}")]
    InvalidConfig { field: String, reason: String },

    #[error("GStreamer initialization error: {0}")]
    GStreamerInitError(String),

    #[error("GStreamer pipeline error: {0}")]
    GStreamerPipelineError(String),

    #[error("GStreamer state change error: {0}")]
    GStreamerStateError(String),

    #[error("Camera not found: {0}")]
    CameraNotFound(String),

    #[error("Camera '{0}' is already running")]
    CameraAlreadyRunning(String),

    #[error("Max restart attempts exceeded for camera '{0}'")]
    MaxRestartsExceeded(String),

    #[error("Directory creation failed: {path} - {reason}")]
    DirectoryCreationFailed { path: String, reason: String },

    #[error("File operation failed: {operation} on {path} - {reason}")]
    FileOperationFailed {
        operation: String,
        path: String,
        reason: String,
    },

    #[error("Invalid split value: {0}")]
    InvalidSplitValue(String),

    #[error("Invalid timestamp in {context}: {reason}")]
    InvalidTimestamp { context: String, reason: String },

    #[error("Preview generation failed for camera {camera}: {details}")]
    PreviewGenerationFailed { camera: String, details: String },

    #[error("Retention cleanup error: {0}")]
    RetentionCleanupError(String),

    #[error("Signal handling error: {0}")]
    SignalError(String),

    #[error("Task join error: {0}")]
    TaskJoinError(String),

    #[error("Channel send error: {0}")]
    ChannelSendError(String),

    #[error("Channel receive error: {0}")]
    ChannelRecvError(String),

    #[error("Shutdown in progress")]
    ShutdownInProgress,

    #[error("Internal error: {0}")]
    Internal(String),
}

impl SecCamError {
    /// Check if the error is recoverable (should retry)
    pub fn is_recoverable(&self) -> bool {
        matches!(
            self,
            SecCamError::RtspConnectionFailed { .. }
                | SecCamError::StreamTimeout(_)
                | SecCamError::StreamReadError { .. }
                | SecCamError::GStreamerStateError(_)
        )
    }

    /// Check if the error is a configuration error (fail fast)
    pub fn is_config_error(&self) -> bool {
        matches!(
            self,
            SecCamError::ConfigError(_)
                | SecCamError::ConfigFileNotFound(_)
                | SecCamError::InvalidConfig { .. }
                | SecCamError::InvalidSplitValue(_)
        )
    }

    /// Check if the error is fatal (should shutdown gracefully)
    pub fn is_fatal(&self) -> bool {
        matches!(
            self,
            SecCamError::GStreamerInitError(_)
                | SecCamError::MaxRestartsExceeded(_)
                | SecCamError::ShutdownInProgress
        )
    }
}

pub type Result<T> = std::result::Result<T, SecCamError>;
