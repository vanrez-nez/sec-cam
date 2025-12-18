use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    routing::{get, post},
    Json, Router,
};
use chrono::Utc;
use sqlx::SqlitePool;

use crate::db::models::{
    CreateExportRequest, ExportFilter, ExportJob, ExportJobResponse, PaginatedExports,
};
use crate::error::{ApiError, ApiResult};
use crate::exports::cleanup::kill_export_job;
use crate::exports::WorkerPool;
use crate::streaming::file_server::stream_video_file;

/// Shared state for exports router
#[derive(Clone)]
pub struct ExportsState {
    pub pool: SqlitePool,
    pub worker_pool: WorkerPool,
}

/// Create exports router
pub fn router() -> Router<ExportsState> {
    Router::new()
        .route("/", post(create_export).get(list_exports))
        .route("/:job_id", get(get_export_status).delete(cancel_export))
        .route("/:job_id/download", get(download_export))
}

/// Create a new export job
///
/// Request body (supports two time range formats):
/// 1. Duration-based:
/// ```json
/// {
///   "camera_id": "camera-test-camera",
///   "start_time": "2025-12-16T10:00:00Z",
///   "duration_secs": 3600,
///   "output_format": "mp4",
///   "resolution": "1280x720",
///   "speed_factor": 2.0
/// }
/// ```
///
/// 2. Range-based:
/// ```json
/// {
///   "camera_id": "camera-test-camera",
///   "start_time": "2025-12-16T10:00:00Z",
///   "end_time": "2025-12-16T11:00:00Z",
///   "output_format": "mp4",
///   "resolution": "1280x720",
///   "speed_factor": 1.0
/// }
/// ```
async fn create_export(
    State(state): State<ExportsState>,
    Json(request): Json<CreateExportRequest>,
) -> ApiResult<Json<ExportJobResponse>> {
    // Validate request
    validate_export_request(&request)?;

    // Convert time range to start/end
    let (start_time, end_time) = request.time_range.to_range();

    // Generate job ID
    let job_id = uuid::Uuid::new_v4().to_string();

    // Insert job into database
    ExportJob::insert(
        &state.pool,
        job_id.clone(),
        request.camera_id.clone(),
        start_time,
        end_time,
        request.output_format.clone(),
        request.resolution.clone(),
        request.speed_factor,
    )
    .await?;

    // Notify workers
    state.worker_pool.notify_job(job_id.clone()).await;

    // Fetch the created job
    let job = ExportJob::find_by_job_id(&state.pool, &job_id)
        .await?
        .ok_or_else(|| ApiError::Internal("Failed to fetch created job".to_string()))?;

    Ok(Json(ExportJobResponse::from(job)))
}

/// Get export job status
async fn get_export_status(
    State(state): State<ExportsState>,
    Path(job_id): Path<String>,
) -> ApiResult<Json<ExportJobResponse>> {
    let job = ExportJob::find_by_job_id(&state.pool, &job_id)
        .await?
        .ok_or_else(|| ApiError::NotFound(format!("Export job {} not found", job_id)))?;

    Ok(Json(ExportJobResponse::from(job)))
}

/// List export jobs with filtering and pagination
///
/// Query parameters:
/// - camera_id: Filter by camera ID
/// - status: Filter by status (pending, queued, processing, completed, failed, cancelled)
/// - page: Page number (default: 1)
/// - per_page: Results per page (default: 50)
async fn list_exports(
    State(state): State<ExportsState>,
    Query(filter): Query<ExportFilter>,
) -> ApiResult<Json<PaginatedExports>> {
    let result = ExportJob::list(&state.pool, &filter).await?;
    Ok(Json(result))
}

/// Download completed export file
async fn download_export(
    State(state): State<ExportsState>,
    Path(job_id): Path<String>,
    headers: HeaderMap,
) -> ApiResult<impl axum::response::IntoResponse> {
    // Get job from database
    let job = ExportJob::find_by_job_id(&state.pool, &job_id)
        .await?
        .ok_or_else(|| ApiError::NotFound(format!("Export job {} not found", job_id)))?;

    // Check if job is completed
    if job.status != "completed" {
        return Err(ApiError::InvalidInput(format!(
            "Export job is not completed (status: {})",
            job.status
        )));
    }

    // Get output path
    let output_path = job
        .output_path
        .ok_or_else(|| ApiError::Internal("Export job has no output path".to_string()))?;

    // Stream the file
    stream_video_file(&output_path, headers).await
}

/// Cancel an export job
async fn cancel_export(
    State(state): State<ExportsState>,
    Path(job_id): Path<String>,
) -> ApiResult<Json<ExportJobResponse>> {
    // Kill the job (handles process termination and status update)
    kill_export_job(&state.pool, &job_id)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    // Fetch updated job
    let job = ExportJob::find_by_job_id(&state.pool, &job_id)
        .await?
        .ok_or_else(|| ApiError::NotFound(format!("Export job {} not found", job_id)))?;

    Ok(Json(ExportJobResponse::from(job)))
}

/// Validate export request parameters
fn validate_export_request(request: &CreateExportRequest) -> ApiResult<()> {
    let (start_time, end_time) = request.time_range.to_range();

    // Validate time range
    if end_time <= start_time {
        return Err(ApiError::InvalidInput(
            "end_time must be after start_time".to_string(),
        ));
    }

    let duration_secs = (end_time - start_time).num_seconds();

    // Max 24 hours
    if duration_secs > 86400 {
        return Err(ApiError::InvalidInput(
            "Export duration cannot exceed 24 hours".to_string(),
        ));
    }

    // Validate speed factor (0.25 to 4.0)
    if request.speed_factor < 0.25 || request.speed_factor > 4.0 {
        return Err(ApiError::InvalidInput(
            "speed_factor must be between 0.25 and 4.0".to_string(),
        ));
    }

    // Validate output format
    let valid_formats = ["mp4", "mkv", "webm"];
    if !valid_formats.contains(&request.output_format.as_str()) {
        return Err(ApiError::InvalidInput(format!(
            "output_format must be one of: {}",
            valid_formats.join(", ")
        )));
    }

    // Validate resolution format if provided
    if let Some(ref resolution) = request.resolution {
        // Simple regex check: digits x digits (e.g., "1920x1080")
        if !resolution.contains('x') {
            return Err(ApiError::InvalidInput(
                "resolution must be in format WIDTHxHEIGHT (e.g., 1920x1080)".to_string(),
            ));
        }

        let parts: Vec<&str> = resolution.split('x').collect();
        if parts.len() != 2
            || parts[0].parse::<u32>().is_err()
            || parts[1].parse::<u32>().is_err()
        {
            return Err(ApiError::InvalidInput(
                "resolution must be in format WIDTHxHEIGHT with valid numbers".to_string(),
            ));
        }
    }

    // Validate start time is not too far in the past (prevent excessive disk usage)
    let now = Utc::now();
    if start_time > now {
        return Err(ApiError::InvalidInput(
            "start_time cannot be in the future".to_string(),
        ));
    }

    Ok(())
}
