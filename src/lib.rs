pub mod camera;
pub mod config;
pub mod error;
pub mod monitoring;
pub mod preview;
pub mod service;
pub mod storage;

pub use error::SecCamError;
pub type Result<T> = std::result::Result<T, SecCamError>;
