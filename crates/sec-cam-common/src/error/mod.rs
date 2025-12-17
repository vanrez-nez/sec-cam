pub mod types;

pub use types::SecCamError;

/// Result type for sec-cam operations
pub type Result<T> = std::result::Result<T, SecCamError>;
