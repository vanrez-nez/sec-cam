-- Export jobs table
-- Tracks video export requests, processing status, and metadata

CREATE TABLE export_jobs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    job_id TEXT NOT NULL UNIQUE,           -- UUID for external reference

    -- Request parameters
    camera_id TEXT NOT NULL,
    start_time DATETIME NOT NULL,          -- Export start timestamp
    end_time DATETIME NOT NULL,            -- Export end timestamp

    -- Processing options
    output_format TEXT NOT NULL,           -- mp4, mkv, webm
    resolution TEXT,                       -- "1280x720", "1920x1080", or null (original)
    speed_factor REAL NOT NULL DEFAULT 1.0,-- 0.25 (slow-mo) to 4.0 (timelapse)

    -- Job status tracking
    status TEXT NOT NULL DEFAULT 'pending',-- pending, queued, processing, completed, failed, cancelled
    progress_percent INTEGER DEFAULT 0,    -- 0-100
    error_message TEXT,                    -- Error details if failed

    -- File output
    output_path TEXT,                      -- Path to completed export file
    output_size_bytes INTEGER,             -- Size of final file

    -- Process tracking
    ffmpeg_pid INTEGER,                    -- Process ID for cancellation

    -- Timestamps
    created_at DATETIME NOT NULL,
    started_at DATETIME,                   -- When processing began
    completed_at DATETIME,                 -- When finished (success or failure)
    expires_at DATETIME NOT NULL,          -- TTL expiration (created_at + 24h)

    -- Metadata
    source_recording_ids TEXT              -- JSON array of recording IDs used
);

-- Indexes for efficient queries
CREATE INDEX idx_export_jobs_job_id ON export_jobs(job_id);
CREATE INDEX idx_export_jobs_status ON export_jobs(status);
CREATE INDEX idx_export_jobs_created_at ON export_jobs(created_at);
CREATE INDEX idx_export_jobs_expires_at ON export_jobs(expires_at);
CREATE INDEX idx_export_jobs_camera_id ON export_jobs(camera_id);
