-- Initial database schema for sec-cam-api
-- Indexes recordings from the sec-cam recording service

-- Core recordings index
-- Stores metadata about all recorded video files
CREATE TABLE recordings (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    camera_id TEXT NOT NULL,
    camera_name TEXT NOT NULL,
    filename TEXT NOT NULL,
    file_path TEXT NOT NULL UNIQUE,

    -- Time information (parsed from filename and FFprobe)
    start_time DATETIME NOT NULL,      -- Parsed from filename timestamp
    end_time DATETIME,                 -- From FFprobe or calculated
    created_at DATETIME NOT NULL,      -- File creation time

    -- Video metadata (from FFprobe)
    duration_secs INTEGER,             -- Duration in seconds
    file_size_bytes INTEGER NOT NULL,  -- File size for search/filtering
    codec TEXT,                        -- Video codec (h264, h265, etc.)
    resolution TEXT,                   -- Resolution (1920x1080, etc.)
    fps INTEGER,                       -- Frames per second

    -- Recording status
    status TEXT NOT NULL DEFAULT 'active',  -- active, deleted, corrupted
    indexed_at DATETIME NOT NULL       -- When this record was added to DB
);

-- Indexes for fast queries
CREATE INDEX idx_recordings_camera_id ON recordings(camera_id);
CREATE INDEX idx_recordings_start_time ON recordings(start_time);
CREATE INDEX idx_recordings_camera_time ON recordings(camera_id, start_time);
CREATE INDEX idx_recordings_status ON recordings(status);

-- Camera status tracking
-- Synced from recording service via IPC or polling
CREATE TABLE camera_status (
    camera_id TEXT PRIMARY KEY,
    camera_name TEXT NOT NULL,
    enabled BOOLEAN NOT NULL,
    recording_state TEXT NOT NULL,     -- stopped, recording, error, unknown
    last_heartbeat DATETIME,           -- Last time we received status update
    error_message TEXT,                -- Error details if recording_state = 'error'
    updated_at DATETIME NOT NULL
);

-- Live stream sessions
-- Tracks active HLS proxy sessions for cleanup
CREATE TABLE stream_sessions (
    session_id TEXT PRIMARY KEY,
    camera_id TEXT NOT NULL,
    started_at DATETIME NOT NULL,
    last_access DATETIME NOT NULL,
    format TEXT NOT NULL,              -- hls, direct
    pid INTEGER                        -- FFmpeg process ID (for cleanup)
);

CREATE INDEX idx_stream_sessions_camera ON stream_sessions(camera_id);
CREATE INDEX idx_stream_sessions_last_access ON stream_sessions(last_access);
