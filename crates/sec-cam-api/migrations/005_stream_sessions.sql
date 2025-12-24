-- Create stream_sessions table for WebRTC session tracking
CREATE TABLE IF NOT EXISTS stream_sessions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    session_id TEXT NOT NULL UNIQUE,
    camera_id TEXT NOT NULL,
    started_at DATETIME NOT NULL,
    last_activity DATETIME NOT NULL,
    ended_at DATETIME,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- Create indexes for fast queries
CREATE INDEX idx_stream_sessions_camera_id ON stream_sessions(camera_id);
CREATE INDEX idx_stream_sessions_started_at ON stream_sessions(started_at);
CREATE INDEX idx_stream_sessions_last_activity ON stream_sessions(last_activity);
