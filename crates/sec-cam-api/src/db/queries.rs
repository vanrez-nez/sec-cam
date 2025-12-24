use chrono::Utc;
use sqlx::{Row, SqlitePool};

use super::models::{
    CameraStatus, ExportFilter, ExportJob, ExportJobResponse, NewRecording, NewUser,
    PaginatedExports, PaginatedRecordings, Recording, RecordingFilter, StreamSession, User,
};

/// Recording queries
impl Recording {
    /// Get recording by ID
    pub async fn find_by_id(pool: &SqlitePool, id: i64) -> sqlx::Result<Option<Recording>> {
        sqlx::query_as::<_, Recording>("SELECT * FROM recordings WHERE id = ?")
            .bind(id)
            .fetch_optional(pool)
            .await
    }

    /// Get recording by file path
    pub async fn find_by_path(
        pool: &SqlitePool,
        file_path: &str,
    ) -> sqlx::Result<Option<Recording>> {
        sqlx::query_as::<_, Recording>("SELECT * FROM recordings WHERE file_path = ?")
            .bind(file_path)
            .fetch_optional(pool)
            .await
    }

    /// List recordings with filtering and pagination
    pub async fn list(
        pool: &SqlitePool,
        filter: &RecordingFilter,
    ) -> sqlx::Result<PaginatedRecordings> {
        let mut where_clauses = vec![];
        let mut params: Vec<String> = vec![];

        // Build WHERE clause
        if let Some(camera_id) = &filter.camera_id {
            where_clauses.push("camera_id = ?");
            params.push(camera_id.clone());
        }
        if let Some(start_date) = &filter.start_date {
            where_clauses.push("start_time >= ?");
            params.push(start_date.to_rfc3339());
        }
        if let Some(end_date) = &filter.end_date {
            where_clauses.push("start_time <= ?");
            params.push(end_date.to_rfc3339());
        }
        if let Some(min_duration) = filter.min_duration {
            where_clauses.push("duration_secs >= ?");
            params.push(min_duration.to_string());
        }
        if let Some(max_duration) = filter.max_duration {
            where_clauses.push("duration_secs <= ?");
            params.push(max_duration.to_string());
        }
        if let Some(min_size) = filter.min_size {
            where_clauses.push("file_size_bytes >= ?");
            params.push(min_size.to_string());
        }
        if let Some(max_size) = filter.max_size {
            where_clauses.push("file_size_bytes <= ?");
            params.push(max_size.to_string());
        }
        if let Some(status) = &filter.status {
            where_clauses.push("status = ?");
            params.push(status.clone());
        }

        let where_sql = if where_clauses.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", where_clauses.join(" AND "))
        };

        // Count total records
        let count_sql = format!("SELECT COUNT(*) FROM recordings {}", where_sql);
        let mut count_query = sqlx::query(&count_sql);
        for param in &params {
            count_query = count_query.bind(param);
        }
        let total: i64 = count_query.fetch_one(pool).await?.get(0);

        // Build ORDER BY clause
        let sort_by = filter.sort_by.as_deref().unwrap_or("start_time");
        let order = filter.order.as_deref().unwrap_or("desc");
        let order_sql = format!("ORDER BY {} {}", sort_by, order);

        // Pagination
        let page = filter.page.unwrap_or(1).max(1);
        let per_page = filter.per_page.unwrap_or(50).min(1000); // Max 1000 per page
        let offset = (page - 1) * per_page;

        // Fetch records
        let fetch_sql = format!(
            "SELECT * FROM recordings {} {} LIMIT ? OFFSET ?",
            where_sql, order_sql
        );
        let mut fetch_query = sqlx::query_as::<_, Recording>(&fetch_sql);
        for param in &params {
            fetch_query = fetch_query.bind(param);
        }
        fetch_query = fetch_query.bind(per_page as i64).bind(offset as i64);

        let recordings = fetch_query.fetch_all(pool).await?;

        let total_pages = ((total as f64) / (per_page as f64)).ceil() as u32;

        Ok(PaginatedRecordings {
            recordings,
            total,
            page,
            per_page,
            total_pages,
        })
    }

    /// Insert new recording
    pub async fn insert(pool: &SqlitePool, recording: NewRecording) -> sqlx::Result<i64> {
        let result = sqlx::query(
            r#"
            INSERT INTO recordings (
                camera_id, camera_name, filename, file_path,
                start_time, end_time, created_at,
                duration_secs, file_size_bytes, codec, resolution, fps,
                status, indexed_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&recording.camera_id)
        .bind(&recording.camera_name)
        .bind(&recording.filename)
        .bind(&recording.file_path)
        .bind(recording.start_time)
        .bind(recording.end_time)
        .bind(recording.created_at)
        .bind(recording.duration_secs)
        .bind(recording.file_size_bytes)
        .bind(&recording.codec)
        .bind(&recording.resolution)
        .bind(recording.fps)
        .bind(&recording.status)
        .bind(recording.indexed_at)
        .execute(pool)
        .await?;

        Ok(result.last_insert_rowid())
    }

    /// Mark recording as deleted (soft delete)
    pub async fn mark_deleted(pool: &SqlitePool, id: i64) -> sqlx::Result<bool> {
        let result = sqlx::query("UPDATE recordings SET status = 'deleted' WHERE id = ?")
            .bind(id)
            .execute(pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    /// Delete recording permanently
    pub async fn delete(pool: &SqlitePool, id: i64) -> sqlx::Result<bool> {
        let result = sqlx::query("DELETE FROM recordings WHERE id = ?")
            .bind(id)
            .execute(pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }
}

/// Camera status queries
impl CameraStatus {
    /// Get camera status by ID
    pub async fn find_by_id(
        pool: &SqlitePool,
        camera_id: &str,
    ) -> sqlx::Result<Option<CameraStatus>> {
        sqlx::query_as::<_, CameraStatus>("SELECT * FROM camera_status WHERE camera_id = ?")
            .bind(camera_id)
            .fetch_optional(pool)
            .await
    }

    /// List all camera statuses
    pub async fn list(pool: &SqlitePool) -> sqlx::Result<Vec<CameraStatus>> {
        sqlx::query_as::<_, CameraStatus>("SELECT * FROM camera_status ORDER BY camera_name")
            .fetch_all(pool)
            .await
    }

    /// Upsert camera status
    pub async fn upsert(pool: &SqlitePool, status: &CameraStatus) -> sqlx::Result<()> {
        sqlx::query(
            r#"
            INSERT INTO camera_status (
                camera_id, camera_name, enabled, recording_state,
                connection_status, last_heartbeat, last_ping,
                error_message, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(camera_id) DO UPDATE SET
                camera_name = excluded.camera_name,
                enabled = excluded.enabled,
                recording_state = excluded.recording_state,
                connection_status = COALESCE(excluded.connection_status, camera_status.connection_status),
                last_heartbeat = excluded.last_heartbeat,
                last_ping = COALESCE(excluded.last_ping, camera_status.last_ping),
                error_message = excluded.error_message,
                updated_at = excluded.updated_at
            "#,
        )
        .bind(&status.camera_id)
        .bind(&status.camera_name)
        .bind(status.enabled)
        .bind(&status.recording_state)
        .bind(&status.connection_status)
        .bind(status.last_heartbeat)
        .bind(status.last_ping)
        .bind(&status.error_message)
        .bind(status.updated_at)
        .execute(pool)
        .await?;

        Ok(())
    }
}

/// Stream session queries
impl StreamSession {
    /// Get session by ID
    pub async fn find_by_id(
        pool: &SqlitePool,
        session_id: &str,
    ) -> sqlx::Result<Option<StreamSession>> {
        sqlx::query_as::<_, StreamSession>("SELECT * FROM stream_sessions WHERE session_id = ?")
            .bind(session_id)
            .fetch_optional(pool)
            .await
    }

    /// Insert new session
    pub async fn insert(pool: &SqlitePool, session: &StreamSession) -> sqlx::Result<()> {
        sqlx::query(
            r#"
            INSERT INTO stream_sessions (
                session_id, camera_id, started_at, last_access, format, pid
            ) VALUES (?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&session.session_id)
        .bind(&session.camera_id)
        .bind(session.started_at)
        .bind(session.last_access)
        .bind(&session.format)
        .bind(session.pid)
        .execute(pool)
        .await?;

        Ok(())
    }

    /// Update last access time
    pub async fn update_access(pool: &SqlitePool, session_id: &str) -> sqlx::Result<()> {
        sqlx::query("UPDATE stream_sessions SET last_access = ? WHERE session_id = ?")
            .bind(Utc::now())
            .bind(session_id)
            .execute(pool)
            .await?;

        Ok(())
    }

    /// Delete session
    pub async fn delete(pool: &SqlitePool, session_id: &str) -> sqlx::Result<bool> {
        let result = sqlx::query("DELETE FROM stream_sessions WHERE session_id = ?")
            .bind(session_id)
            .execute(pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    /// List stale sessions (not accessed for duration)
    pub async fn find_stale(
        pool: &SqlitePool,
        timeout_secs: i64,
    ) -> sqlx::Result<Vec<StreamSession>> {
        let cutoff = Utc::now() - chrono::Duration::seconds(timeout_secs);

        sqlx::query_as::<_, StreamSession>(
            "SELECT * FROM stream_sessions WHERE last_access < ?",
        )
        .bind(cutoff)
        .fetch_all(pool)
        .await
    }
}

/// Export job queries
impl ExportJob {
    /// Insert new export job
    pub async fn insert(
        pool: &SqlitePool,
        job_id: String,
        camera_id: String,
        start_time: chrono::DateTime<Utc>,
        end_time: chrono::DateTime<Utc>,
        output_format: String,
        resolution: Option<String>,
        speed_factor: f64,
    ) -> sqlx::Result<String> {
        let created_at = Utc::now();
        let expires_at = created_at + chrono::Duration::hours(24);

        sqlx::query(
            r#"
            INSERT INTO export_jobs (
                job_id, camera_id, start_time, end_time,
                output_format, resolution, speed_factor,
                status, progress_percent,
                created_at, expires_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, 'pending', 0, ?, ?)
            "#,
        )
        .bind(&job_id)
        .bind(&camera_id)
        .bind(start_time)
        .bind(end_time)
        .bind(&output_format)
        .bind(&resolution)
        .bind(speed_factor)
        .bind(created_at)
        .bind(expires_at)
        .execute(pool)
        .await?;

        Ok(job_id)
    }

    /// Find export job by job_id
    pub async fn find_by_job_id(
        pool: &SqlitePool,
        job_id: &str,
    ) -> sqlx::Result<Option<ExportJob>> {
        sqlx::query_as::<_, ExportJob>("SELECT * FROM export_jobs WHERE job_id = ?")
            .bind(job_id)
            .fetch_optional(pool)
            .await
    }

    /// List export jobs with filtering and pagination
    pub async fn list(
        pool: &SqlitePool,
        filter: &ExportFilter,
    ) -> sqlx::Result<PaginatedExports> {
        let mut where_clauses = vec![];
        let mut params: Vec<String> = vec![];

        // Build WHERE clause
        if let Some(camera_id) = &filter.camera_id {
            where_clauses.push("camera_id = ?");
            params.push(camera_id.clone());
        }
        if let Some(status) = &filter.status {
            where_clauses.push("status = ?");
            params.push(status.clone());
        }

        let where_sql = if where_clauses.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", where_clauses.join(" AND "))
        };

        // Count total records
        let count_sql = format!("SELECT COUNT(*) FROM export_jobs {}", where_sql);
        let mut count_query = sqlx::query(&count_sql);
        for param in &params {
            count_query = count_query.bind(param);
        }
        let total: i64 = count_query.fetch_one(pool).await?.get(0);

        // Pagination
        let page = filter.page.unwrap_or(1).max(1);
        let per_page = filter.per_page.unwrap_or(50).min(1000);
        let offset = (page - 1) * per_page;

        // Fetch records
        let fetch_sql = format!(
            "SELECT * FROM export_jobs {} ORDER BY created_at DESC LIMIT ? OFFSET ?",
            where_sql
        );
        let mut fetch_query = sqlx::query_as::<_, ExportJob>(&fetch_sql);
        for param in &params {
            fetch_query = fetch_query.bind(param);
        }
        fetch_query = fetch_query.bind(per_page as i64).bind(offset as i64);

        let jobs = fetch_query.fetch_all(pool).await?;
        let exports: Vec<ExportJobResponse> = jobs.into_iter().map(|j| j.into()).collect();

        let total_pages = ((total as f64) / (per_page as f64)).ceil() as u32;

        Ok(PaginatedExports {
            exports,
            total,
            page,
            per_page,
            total_pages,
        })
    }

    /// Update export job status
    pub async fn update_status(
        pool: &SqlitePool,
        job_id: &str,
        status: &str,
    ) -> sqlx::Result<()> {
        sqlx::query("UPDATE export_jobs SET status = ? WHERE job_id = ?")
            .bind(status)
            .bind(job_id)
            .execute(pool)
            .await?;

        Ok(())
    }

    /// Update export job progress
    pub async fn update_progress(
        pool: &SqlitePool,
        job_id: &str,
        progress_percent: i64,
    ) -> sqlx::Result<()> {
        sqlx::query("UPDATE export_jobs SET progress_percent = ? WHERE job_id = ?")
            .bind(progress_percent)
            .bind(job_id)
            .execute(pool)
            .await?;

        Ok(())
    }

    /// Update FFmpeg process ID
    pub async fn update_pid(pool: &SqlitePool, job_id: &str, pid: i64) -> sqlx::Result<()> {
        sqlx::query("UPDATE export_jobs SET ffmpeg_pid = ? WHERE job_id = ?")
            .bind(pid)
            .bind(job_id)
            .execute(pool)
            .await?;

        Ok(())
    }

    /// Mark export job as completed
    pub async fn complete(
        pool: &SqlitePool,
        job_id: &str,
        output_path: &str,
        output_size_bytes: i64,
    ) -> sqlx::Result<()> {
        sqlx::query(
            r#"
            UPDATE export_jobs
            SET status = 'completed',
                progress_percent = 100,
                output_path = ?,
                output_size_bytes = ?,
                completed_at = ?
            WHERE job_id = ?
            "#,
        )
        .bind(output_path)
        .bind(output_size_bytes)
        .bind(Utc::now())
        .bind(job_id)
        .execute(pool)
        .await?;

        Ok(())
    }

    /// Mark export job as failed
    pub async fn fail(pool: &SqlitePool, job_id: &str, error_message: &str) -> sqlx::Result<()> {
        sqlx::query(
            r#"
            UPDATE export_jobs
            SET status = 'failed',
                error_message = ?,
                completed_at = ?
            WHERE job_id = ?
            "#,
        )
        .bind(error_message)
        .bind(Utc::now())
        .bind(job_id)
        .execute(pool)
        .await?;

        Ok(())
    }

    /// Delete export job
    pub async fn delete(pool: &SqlitePool, job_id: &str) -> sqlx::Result<bool> {
        let result = sqlx::query("DELETE FROM export_jobs WHERE job_id = ?")
            .bind(job_id)
            .execute(pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    /// Find jobs that are expired (for cleanup)
    pub async fn find_expired(pool: &SqlitePool) -> sqlx::Result<Vec<ExportJob>> {
        sqlx::query_as::<_, ExportJob>(
            r#"
            SELECT * FROM export_jobs
            WHERE expires_at < ?
              AND status IN ('completed', 'failed', 'cancelled')
            "#,
        )
        .bind(Utc::now())
        .fetch_all(pool)
        .await
    }

    /// Find jobs stuck in processing (for cleanup)
    pub async fn find_stale(pool: &SqlitePool, timeout_hours: i64) -> sqlx::Result<Vec<ExportJob>> {
        let cutoff = Utc::now() - chrono::Duration::hours(timeout_hours);

        sqlx::query_as::<_, ExportJob>(
            r#"
            SELECT * FROM export_jobs
            WHERE status = 'processing'
              AND started_at < ?
            "#,
        )
        .bind(cutoff)
        .fetch_all(pool)
        .await
    }
}

// ===== User Authentication Queries =====

impl User {
    /// Find user by username (for authentication)
    pub async fn find_by_username(
        pool: &SqlitePool,
        username: &str,
    ) -> sqlx::Result<Option<User>> {
        sqlx::query_as::<_, User>("SELECT * FROM users WHERE username = ? AND active = 1")
            .bind(username)
            .fetch_optional(pool)
            .await
    }

    /// Find user by ID
    pub async fn find_by_id(pool: &SqlitePool, id: i64) -> sqlx::Result<Option<User>> {
        sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = ?")
            .bind(id)
            .fetch_optional(pool)
            .await
    }

    /// List all users (for CLI)
    pub async fn list_all(pool: &SqlitePool) -> sqlx::Result<Vec<User>> {
        sqlx::query_as::<_, User>("SELECT * FROM users ORDER BY username")
            .fetch_all(pool)
            .await
    }

    /// Insert new user
    pub async fn insert(pool: &SqlitePool, user: NewUser) -> sqlx::Result<i64> {
        let now = Utc::now();

        let result = sqlx::query(
            r#"
            INSERT INTO users (
                username, password_hash, role, token_expiration_hours,
                created_at, updated_at, active
            ) VALUES (?, ?, ?, ?, ?, ?, 1)
            "#,
        )
        .bind(&user.username)
        .bind(&user.password_hash)
        .bind(&user.role)
        .bind(user.token_expiration_hours)
        .bind(now)
        .bind(now)
        .execute(pool)
        .await?;

        Ok(result.last_insert_rowid())
    }

    /// Update user password
    pub async fn update_password(
        pool: &SqlitePool,
        username: &str,
        new_password_hash: &str,
    ) -> sqlx::Result<bool> {
        let result = sqlx::query(
            "UPDATE users SET password_hash = ?, updated_at = ? WHERE username = ?",
        )
        .bind(new_password_hash)
        .bind(Utc::now())
        .bind(username)
        .execute(pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    /// Update last login timestamp
    pub async fn update_last_login(pool: &SqlitePool, username: &str) -> sqlx::Result<()> {
        sqlx::query("UPDATE users SET last_login = ? WHERE username = ?")
            .bind(Utc::now())
            .bind(username)
            .execute(pool)
            .await?;

        Ok(())
    }

    /// Soft delete user (set active = false)
    pub async fn deactivate(pool: &SqlitePool, username: &str) -> sqlx::Result<bool> {
        let result = sqlx::query(
            "UPDATE users SET active = 0, updated_at = ? WHERE username = ?",
        )
        .bind(Utc::now())
        .bind(username)
        .execute(pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    /// Hard delete user (permanent)
    pub async fn delete_permanently(pool: &SqlitePool, username: &str) -> sqlx::Result<bool> {
        let result = sqlx::query("DELETE FROM users WHERE username = ?")
            .bind(username)
            .execute(pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }
}
