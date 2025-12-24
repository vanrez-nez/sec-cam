-- Add camera ping status tracking
-- Separates camera connectivity (from TCP pings) from recording status (from recorder)

-- Add connection status from ping service
ALTER TABLE camera_status ADD COLUMN connection_status TEXT DEFAULT 'unknown';

-- Add last ping timestamp
ALTER TABLE camera_status ADD COLUMN last_ping DATETIME;

-- Create index for fast status queries
CREATE INDEX idx_camera_status_connection ON camera_status(connection_status);
