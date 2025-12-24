export interface CameraWithStatus {
  id: string;
  name: string;
  enabled: boolean;
  rtsp_url: string;
  username: string;
  password: string;
  recording: RecordingConfig;
  preview: PreviewConfig;
  retention: RetentionConfig;
  reconnect: ReconnectConfig;
  status?: CameraStatus | null;
  preview_url?: string;
}

export interface RecordingConfig {
  enabled: boolean;
  split_method: 'time' | 'size';
  split_value: string;
  codec: string;
  container: string;
}

export interface PreviewConfig {
  enabled: boolean;
  mode: string;
  interval: string;
  resolution: string;
  quality: number;
}

export interface RetentionConfig {
  enabled: boolean;
  keep_hours?: number;
  max_storage_mb?: number;
  min_free_space_mb?: number;
  max_disk_usage_percent?: number;
  check_interval: string;
}

export interface ReconnectConfig {
  max_attempts: number;
  initial_delay_secs: number;
  max_delay_secs: number;
  backoff_multiplier: number;
}

export interface CameraStatus {
  connection_status: string;  // "online" | "offline" | "unknown"
  recording_status: string;   // "recording" | "idle" | "error"
  last_heartbeat?: number | null;
  last_ping?: number | null;
  updated_at: number;
}

export type ConnectionState = 'online' | 'offline' | 'unknown';
export type RecordingState = 'recording' | 'idle' | 'error';

export function getStatusColor(state: string): string {
  switch (state) {
    case 'online':
      return 'var(--color-success)';
    case 'offline':
      return 'var(--color-secondary)';
    case 'unknown':
      return 'var(--color-warning)';
    default:
      return 'var(--color-secondary)';
  }
}

export function getStatusIcon(state: string): string {
  switch (state) {
    case 'online':
      return 'status-recording';
    case 'offline':
      return 'status-offline';
    case 'unknown':
      return 'help-circle';
    default:
      return 'status-offline';
  }
}

export function getRecordingStatusColor(state: string): string {
  switch (state) {
    case 'recording':
      return 'var(--color-success)';
    case 'idle':
      return 'var(--color-warning)';
    case 'error':
      return 'var(--color-error)';
    default:
      return 'var(--color-secondary)';
  }
}

export function getRecordingStatusIcon(state: string): string {
  switch (state) {
    case 'recording':
      return 'video';
    case 'idle':
      return 'pause-circle';
    case 'error':
      return 'alert-circle';
    default:
      return 'help-circle';
  }
}

export function formatTimestamp(timestamp: number | null | undefined): string {
  if (!timestamp) return 'Never';

  const now = Date.now() / 1000;
  const diff = now - timestamp;

  if (diff < 60) return 'Just now';
  if (diff < 3600) return `${Math.floor(diff / 60)} min ago`;
  if (diff < 86400) return `${Math.floor(diff / 3600)} hours ago`;
  return `${Math.floor(diff / 86400)} days ago`;
}
