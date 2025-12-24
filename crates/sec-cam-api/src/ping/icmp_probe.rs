use tokio::process::Command;
use tracing::{debug, warn};
use url::Url;

/// Extract host from RTSP URL
pub fn parse_rtsp_host(rtsp_url: &str) -> Result<String, String> {
    let url = Url::parse(rtsp_url)
        .map_err(|e| format!("Invalid RTSP URL: {}", e))?;

    let host = url.host_str()
        .ok_or_else(|| "No host in RTSP URL".to_string())?;

    Ok(host.to_string())
}

/// Test camera connectivity using ICMP ping
pub async fn icmp_ping(rtsp_url: &str, timeout_secs: u64) -> bool {
    match parse_rtsp_host(rtsp_url) {
        Ok(host) => {
            debug!("Pinging camera at {}", host);

            // Use system ping command
            // macOS ping: -c count, -W timeout in milliseconds, -t timeout in seconds
            let result = Command::new("ping")
                .arg("-c")
                .arg("1")
                .arg("-W")
                .arg(format!("{}", timeout_secs * 1000))
                .arg(&host)
                .output()
                .await;

            match result {
                Ok(output) => {
                    let success = output.status.success();
                    if success {
                        debug!("Ping successful: {}", host);
                    } else {
                        debug!("Ping failed: {}", host);
                    }
                    success
                }
                Err(e) => {
                    warn!("Failed to execute ping command for {}: {}", host, e);
                    false
                }
            }
        }
        Err(e) => {
            warn!("Failed to parse RTSP URL '{}': {}", rtsp_url, e);
            false
        }
    }
}
