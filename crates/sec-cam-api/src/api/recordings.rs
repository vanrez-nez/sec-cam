use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    routing::get,
    Json, Router,
};
use sqlx::SqlitePool;

use crate::db::models::{Recording, RecordingFilter};
use crate::error::{ApiError, ApiResult};
use crate::streaming::file_server::stream_video_file;

/// Create recordings router
pub fn router() -> Router<SqlitePool> {
    Router::new()
        .route("/", get(list_recordings))
        .route("/:id", get(get_recording))
        .route("/:id/stream", get(stream_recording))
}

/// List recordings with filtering and pagination
///
/// Query parameters:
/// - camera_id: Filter by camera ID
/// - start_date: Start date (ISO 8601)
/// - end_date: End date (ISO 8601)
/// - min_duration: Minimum duration in seconds
/// - max_duration: Maximum duration in seconds
/// - min_size: Minimum file size in bytes
/// - max_size: Maximum file size in bytes
/// - status: Recording status (active, deleted, corrupted)
/// - page: Page number (default: 1)
/// - per_page: Results per page (default: 50, max: 1000)
/// - sort_by: Sort field (default: start_time)
/// - order: Sort order (asc, desc, default: desc)
async fn list_recordings(
    State(pool): State<SqlitePool>,
    Query(filter): Query<RecordingFilter>,
) -> ApiResult<Json<crate::db::models::PaginatedRecordings>> {
    let result = Recording::list(&pool, &filter).await?;
    Ok(Json(result))
}

/// Get recording by ID
async fn get_recording(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
) -> ApiResult<Json<Recording>> {
    let recording = Recording::find_by_id(&pool, id)
        .await?
        .ok_or_else(|| ApiError::NotFound(format!("Recording with id {} not found", id)))?;

    Ok(Json(recording))
}

/// Stream recording video file with Range support
async fn stream_recording(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
    headers: HeaderMap,
) -> ApiResult<impl axum::response::IntoResponse> {
    // Get recording from database
    let recording = Recording::find_by_id(&pool, id)
        .await?
        .ok_or_else(|| ApiError::NotFound(format!("Recording with id {} not found", id)))?;

    // Stream the file
    stream_video_file(&recording.file_path, headers).await
}
