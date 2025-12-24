use serde::{Deserialize, Serialize};

/// MediaMTX path configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaMtxPathConfig {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_on_demand: Option<bool>,
}

/// MediaMTX path information (response from API)
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaMtxPathInfo {
    pub name: String,
    #[serde(default)]
    pub ready: bool,
    #[serde(default)]
    pub num_readers: u32,
}

/// MediaMTX global configuration response
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaMtxGlobalConfig {
    #[serde(default)]
    pub rtsp_address: String,
    #[serde(default)]
    pub webrtc_address: String,
    #[serde(default)]
    pub api_address: String,
}

/// WebRTC session info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebRtcSessionInfo {
    pub whep_url: String,
}

impl MediaMtxPathConfig {
    /// Create a new path configuration for a camera
    pub fn new_camera_path(camera_id: &str, rtsp_url: &str) -> Self {
        Self {
            name: format!("camera/{}", camera_id),
            source: Some(rtsp_url.to_string()),
            source_on_demand: Some(true),
        }
    }
}
