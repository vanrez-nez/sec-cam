use reqwest::Client;
use sec_cam_common::config::schema::MediaMtxConfig;
use tracing::{debug, error, info, warn};

use super::models::{MediaMtxGlobalConfig, MediaMtxPathConfig, MediaMtxPathInfo};

pub struct MediaMtxClient {
    client: Client,
    api_base_url: String,
    host: String,
    webrtc_port: u16,
}

impl MediaMtxClient {
    /// Create a new MediaMTX client
    pub fn new(config: &MediaMtxConfig) -> Self {
        let api_base_url = format!("http://{}:{}", config.host, config.api_port);

        Self {
            client: Client::new(),
            api_base_url,
            host: config.host.clone(),
            webrtc_port: config.webrtc_port,
        }
    }

    /// Check if MediaMTX is healthy and responding
    /// Note: This requires MediaMTX v1.16+ with HTTP API support
    pub async fn health_check(&self) -> anyhow::Result<bool> {
        let url = format!("{}/v3/config/global/get", self.api_base_url);

        match self.client.get(&url).send().await {
            Ok(response) => {
                if response.status().is_success() {
                    match response.json::<MediaMtxGlobalConfig>().await {
                        Ok(config) => {
                            info!(
                                rtsp = %config.rtsp_address,
                                webrtc = %config.webrtc_address,
                                "MediaMTX is healthy"
                            );
                            Ok(true)
                        }
                        Err(e) => {
                            warn!(error = %e, "Failed to parse MediaMTX config");
                            Ok(false)
                        }
                    }
                } else {
                    warn!(status = %response.status(), "MediaMTX health check failed");
                    Ok(false)
                }
            }
            Err(e) => {
                debug!(error = %e, url = %url, "MediaMTX HTTP API not available (may be older version without API)");
                Ok(false)
            }
        }
    }

    /// Create a basic client that works without HTTP API (for MediaMTX v1.15 and below)
    /// This client can still generate WHEP URLs even if the HTTP API isn't available
    pub fn new_basic(config: &MediaMtxConfig) -> Self {
        Self::new(config)
    }

    /// Get path information for a camera
    pub async fn get_path_info(&self, camera_id: &str) -> anyhow::Result<Option<MediaMtxPathInfo>> {
        let path_name = format!("camera/{}", camera_id);
        let url = format!("{}/v3/paths/get/{}", self.api_base_url, path_name);

        match self.client.get(&url).send().await {
            Ok(response) => {
                if response.status().is_success() {
                    let info = response.json::<MediaMtxPathInfo>().await?;
                    debug!(camera = %camera_id, ready = info.ready, readers = info.num_readers, "Got path info");
                    Ok(Some(info))
                } else if response.status().as_u16() == 404 {
                    debug!(camera = %camera_id, "Path does not exist");
                    Ok(None)
                } else {
                    warn!(camera = %camera_id, status = %response.status(), "Failed to get path info");
                    Ok(None)
                }
            }
            Err(e) => {
                error!(camera = %camera_id, error = %e, "Failed to get path info");
                Err(e.into())
            }
        }
    }

    /// Create or update a path for a camera
    pub async fn create_or_update_path(&self, camera_id: &str, rtsp_url: &str) -> anyhow::Result<()> {
        let path_config = MediaMtxPathConfig::new_camera_path(camera_id, rtsp_url);
        let url = format!("{}/v3/config/paths/add/{}", self.api_base_url, path_config.name);

        match self.client.post(&url).json(&path_config).send().await {
            Ok(response) => {
                if response.status().is_success() {
                    info!(camera = %camera_id, path = %path_config.name, "Created/updated MediaMTX path");
                    Ok(())
                } else {
                    let status = response.status();
                    let body = response.text().await.unwrap_or_default();
                    error!(
                        camera = %camera_id,
                        status = %status,
                        body = %body,
                        "Failed to create/update path"
                    );
                    Err(anyhow::anyhow!("Failed to create path: {}", status))
                }
            }
            Err(e) => {
                error!(camera = %camera_id, error = %e, "Failed to create/update path");
                Err(e.into())
            }
        }
    }

    /// Delete a path for a camera
    pub async fn delete_path(&self, camera_id: &str) -> anyhow::Result<()> {
        let path_name = format!("camera/{}", camera_id);
        let url = format!("{}/v3/config/paths/delete/{}", self.api_base_url, path_name);

        match self.client.post(&url).send().await {
            Ok(response) => {
                if response.status().is_success() {
                    info!(camera = %camera_id, "Deleted MediaMTX path");
                    Ok(())
                } else if response.status().as_u16() == 404 {
                    debug!(camera = %camera_id, "Path does not exist, nothing to delete");
                    Ok(())
                } else {
                    warn!(camera = %camera_id, status = %response.status(), "Failed to delete path");
                    Err(anyhow::anyhow!("Failed to delete path: {}", response.status()))
                }
            }
            Err(e) => {
                error!(camera = %camera_id, error = %e, "Failed to delete path");
                Err(e.into())
            }
        }
    }

    /// Get the WHEP URL for a camera (for WebRTC playback)
    pub fn get_whep_url(&self, camera_id: &str) -> String {
        format!("http://{}:{}/camera/{}/whep", self.host, self.webrtc_port, camera_id)
    }
}
