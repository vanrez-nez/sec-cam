use axum::{
    body::Body,
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::Response,
};
use std::path::Path;
use tokio::io::{AsyncReadExt, AsyncSeekExt};
use tokio_util::io::ReaderStream;
use tracing::{debug, warn};

use crate::error::{ApiError, ApiResult};

/// Stream a video file with HTTP Range support for seeking
pub async fn stream_video_file(file_path: &str, headers: HeaderMap) -> ApiResult<Response> {
    let path = Path::new(file_path);

    // Check if file exists
    if !path.exists() {
        return Err(ApiError::NotFound(format!(
            "Video file not found: {}",
            file_path
        )));
    }

    // Get file size
    let metadata = tokio::fs::metadata(path).await?;
    let file_size = metadata.len();

    // Determine MIME type
    let mime_type = mime_guess::from_path(path)
        .first_or_octet_stream()
        .to_string();

    // Parse Range header if present
    let range = headers.get(header::RANGE);

    if let Some(range_value) = range {
        // Handle range request
        handle_range_request(path, file_size, range_value, &mime_type).await
    } else {
        // Full file response
        handle_full_file(path, file_size, &mime_type).await
    }
}

/// Handle full file request (no range)
async fn handle_full_file(
    path: &Path,
    file_size: u64,
    mime_type: &str,
) -> ApiResult<Response> {
    debug!("Streaming full file: {:?} ({} bytes)", path, file_size);

    let file = tokio::fs::File::open(path).await?;
    let stream = ReaderStream::new(file);
    let body = Body::from_stream(stream);

    let mut response = Response::new(body);
    *response.status_mut() = StatusCode::OK;

    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_str(mime_type).unwrap(),
    );
    response.headers_mut().insert(
        header::CONTENT_LENGTH,
        HeaderValue::from_str(&file_size.to_string()).unwrap(),
    );
    response.headers_mut().insert(
        header::ACCEPT_RANGES,
        HeaderValue::from_static("bytes"),
    );

    Ok(response)
}

/// Handle range request for video seeking
async fn handle_range_request(
    path: &Path,
    file_size: u64,
    range_header: &HeaderValue,
    mime_type: &str,
) -> ApiResult<Response> {
    // Parse range header (e.g., "bytes=0-1024" or "bytes=1024-")
    let range_str = range_header
        .to_str()
        .map_err(|_| ApiError::InvalidInput("Invalid Range header".to_string()))?;

    if !range_str.starts_with("bytes=") {
        return Err(ApiError::InvalidInput(
            "Range header must start with 'bytes='".to_string(),
        ));
    }

    let range_spec = &range_str[6..]; // Skip "bytes="
    let parts: Vec<&str> = range_spec.split('-').collect();

    if parts.len() != 2 {
        return Err(ApiError::InvalidInput("Invalid range format".to_string()));
    }

    // Parse start and end
    let start: u64 = if parts[0].is_empty() {
        // Suffix range (e.g., "-500" means last 500 bytes)
        let suffix_len: u64 = parts[1]
            .parse()
            .map_err(|_| ApiError::InvalidInput("Invalid range suffix".to_string()))?;
        file_size.saturating_sub(suffix_len)
    } else {
        parts[0]
            .parse()
            .map_err(|_| ApiError::InvalidInput("Invalid range start".to_string()))?
    };

    let end: u64 = if parts[1].is_empty() {
        file_size - 1
    } else {
        parts[1]
            .parse::<u64>()
            .map_err(|_| ApiError::InvalidInput("Invalid range end".to_string()))?
            .min(file_size - 1)
    };

    // Validate range
    if start > end || start >= file_size {
        warn!(
            "Invalid range: start={}, end={}, file_size={}",
            start, end, file_size
        );
        return Err(ApiError::InvalidInput("Invalid byte range".to_string()));
    }

    let content_length = end - start + 1;

    debug!(
        "Streaming range: {:?} bytes {}-{}/{} ({} bytes)",
        path, start, end, file_size, content_length
    );

    // Open file and seek to start position
    let mut file = tokio::fs::File::open(path).await?;
    file.seek(std::io::SeekFrom::Start(start)).await?;

    // Create a limited reader for the range
    let limited_reader = file.take(content_length);
    let stream = ReaderStream::new(limited_reader);
    let body = Body::from_stream(stream);

    // Build 206 Partial Content response
    let mut response = Response::new(body);
    *response.status_mut() = StatusCode::PARTIAL_CONTENT;

    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_str(mime_type).unwrap(),
    );
    response.headers_mut().insert(
        header::CONTENT_LENGTH,
        HeaderValue::from_str(&content_length.to_string()).unwrap(),
    );
    response.headers_mut().insert(
        header::CONTENT_RANGE,
        HeaderValue::from_str(&format!("bytes {}-{}/{}", start, end, file_size)).unwrap(),
    );
    response.headers_mut().insert(
        header::ACCEPT_RANGES,
        HeaderValue::from_static("bytes"),
    );

    Ok(response)
}
